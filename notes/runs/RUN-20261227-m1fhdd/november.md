# bbaum-pc-7 linux 2026-11-18 nixos-curiosity-perf-ac vs bbaum-pc-7 linux 2026-12-28 baseline-performance-2

- bbaum-pc-7_2026-12-28_191638_linux_baseline-performance-2 is partial

### System

|  | bbaum-pc-7 linux 2026-11-18 nixos-curiosity-perf-ac | bbaum-pc-7 linux 2026-12-28 baseline-performance-2 |
|---|---:|---:|
| run | bbaum-pc-7_2026-11-18_143844_linux_nixos-curiosity-perf-ac | bbaum-pc-7_2026-12-28_191638_linux_baseline-performance-2 |
| started | 2026-11-18T14:38:44+00:00 | 2026-12-28T19:16:38+00:00 |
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

| metric | unit | bbaum-pc-7 linux 2026-11-18 nixos-curiosity-perf-ac | bbaum-pc-7 linux 2026-12-28 baseline-performance-2 | change |
|---|---:|---:|---:|---:|
| cpu.math_mops | MOps/s | 1,687.20 | 1,744.12 | +3.4% better |
| cpu.math_mops_1core | MOps/s | 136.05 | 136.67 | +0.5% |
| cpu.fp64_gemm | GFLOPS | 411.79 | 412.80 | +0.2% |
| cpu.mem_copy_bandwidth | GB/s | 156.75 | 156.70 | -0.0% |
| cpu.mem_copy_bandwidth_1core | GB/s | 48.35 | 47.98 | -0.8% |
| gpu.mem_copy_bandwidth | GB/s | 253.13 | 251.48 | -0.7% |
| gpu.fp32_fma | TFLOPS | 29.41 | 29.58 | +0.6% |
| gpu.fp32_fma.avg_power | W | 67.59 | 69.57 | +2.9% worse |
| gpu.fp32_fma.efficiency | TFLOPS/W | 0.44 | 0.43 | -2.3% worse |
| gpu.fp32_fma.avg_sm_clock | MHz | 2,503.17 | 2,514.69 | +0.5% |
| gpu.fp16_mma_legacy | TFLOPS | 123.35 | 123.24 | -0.1% |
| gpu.fp16_mma_legacy.avg_power | W | 57.79 | 55.71 | -3.6% better |
| gpu.fp16_mma_legacy.efficiency | TFLOPS/W | 2.13 | 2.21 | +3.6% better |
| gpu.fp16_mma_legacy.avg_sm_clock | MHz | 2,535.00 | 2,535.00 | +0.0% |
| tensor.fp16 | TFLOPS | 124.73 | 125.80 | +0.9% |
| tensor.fp16.avg_power | W | 64.00 | 62.48 | -2.4% better |
| tensor.fp16.efficiency | TFLOPS/W | 1.95 | 2.01 | +3.3% better |
| tensor.fp16.avg_sm_clock | MHz | 2,537.97 | 2,554.67 | +0.7% |
| tensor.fp16_f16acc | TFLOPS | 124.58 | 125.90 | +1.1% better |
| tensor.fp16_f16acc.avg_power | W | 51.74 | 50.43 | -2.5% better |
| tensor.fp16_f16acc.efficiency | TFLOPS/W | 2.41 | 2.50 | +3.7% better |
| tensor.fp16_f16acc.avg_sm_clock | MHz | 2,535.00 | 2,561.00 | +1.0% better |
| tensor.bf16 | TFLOPS | 124.56 | 125.89 | +1.1% better |
| tensor.bf16.avg_power | W | 53.79 | 52.44 | -2.5% better |
| tensor.bf16.efficiency | TFLOPS/W | 2.32 | 2.40 | +3.7% better |
| tensor.bf16.avg_sm_clock | MHz | 2,535.00 | 2,561.00 | +1.0% better |
| tensor.fp8 | TFLOPS | 248.07 | 248.95 | +0.4% |
| tensor.fp8.avg_power | W | 67.96 | 67.93 | -0.0% |
| tensor.fp8.efficiency | TFLOPS/W | 3.65 | 3.66 | +0.4% |
| tensor.fp8.avg_sm_clock | MHz | 2,521.73 | 2,528.00 | +0.2% |
| tensor.nvfp4 | TFLOPS | 486.76 | 490.97 | +0.9% |
| tensor.nvfp4.avg_power | W | 61.86 | 64.22 | +3.8% worse |
| tensor.nvfp4.efficiency | TFLOPS/W | 7.87 | 7.64 | -2.8% worse |
| tensor.nvfp4.avg_sm_clock | MHz | 2,473.48 | 2,495.78 | +0.9% |
| tensor.mxfp4 | TFLOPS | 488.33 | 491.81 | +0.7% |
| tensor.mxfp4.avg_power | W | 61.72 | 63.33 | +2.6% worse |
| tensor.mxfp4.efficiency | TFLOPS/W | 7.91 | 7.77 | -1.9% worse |
| tensor.mxfp4.avg_sm_clock | MHz | 2,482.79 | 2,502.00 | +0.8% |
| tensor.fp16_sparse | TFLOPS | 243.38 | 246.24 | +1.2% better |
| tensor.fp16_sparse.avg_power | W | 61.60 | 63.22 | +2.6% worse |
| tensor.fp16_sparse.efficiency | TFLOPS/W | 3.95 | 3.89 | -1.4% worse |
| tensor.fp16_sparse.avg_sm_clock | MHz | 2,474.56 | 2,502.00 | +1.1% better |
| tensor.fp8_sparse | TFLOPS | 480.12 | 488.12 | +1.7% better |
| tensor.fp8_sparse.avg_power | W | 61.48 | 63.33 | +3.0% worse |
| tensor.fp8_sparse.efficiency | TFLOPS/W | 7.81 | 7.71 | -1.3% worse |
| tensor.fp8_sparse.avg_sm_clock | MHz | 2,440.38 | 2,482.05 | +1.7% better |
| tensor.nvfp4_sparse | TFLOPS | 944.09 | 963.32 | +2.0% better |
| tensor.nvfp4_sparse.avg_power | W | 61.23 | 63.24 | +3.3% worse |
| tensor.nvfp4_sparse.efficiency | TFLOPS/W | 15.42 | 15.23 | -1.2% worse |
| tensor.nvfp4_sparse.avg_sm_clock | MHz | 2,403.35 | 2,454.05 | +2.1% better |
| cublaslt.fp32 | TFLOPS | 13.33 | 13.67 | +2.6% better |
| cublaslt.fp32.avg_power | W | 56.04 | 58.93 | +5.2% worse |
| cublaslt.fp32.efficiency | TFLOPS/W | 0.24 | 0.23 | -2.4% worse |
| cublaslt.fp32.avg_sm_clock | MHz | 1,951.61 | 2,002.99 | +2.6% better |
| cublaslt.tf32 | TFLOPS | 44.35 | 46.10 | +3.9% better |
| cublaslt.tf32.avg_power | W | 50.98 | 54.21 | +6.3% worse |
| cublaslt.tf32.efficiency | TFLOPS/W | 0.87 | 0.85 | -2.3% worse |
| cublaslt.tf32.avg_sm_clock | MHz | 1,951.12 | 2,005.85 | +2.8% better |
| cublaslt.fp16 | TFLOPS | 76.35 | 79.90 | +4.7% better |
| cublaslt.fp16.avg_power | W | 50.85 | 53.21 | +4.6% worse |
| cublaslt.fp16.efficiency | TFLOPS/W | 1.50 | 1.50 | +0.0% |
| cublaslt.fp16.avg_sm_clock | MHz | 1,796.67 | 1,870.92 | +4.1% better |
| cublaslt.bf16 | TFLOPS | 79.00 | 83.28 | +5.4% better |
| cublaslt.bf16.avg_power | W | 51.50 | 54.12 | +5.1% worse |
| cublaslt.bf16.efficiency | TFLOPS/W | 1.53 | 1.54 | +0.3% |
| cublaslt.bf16.avg_sm_clock | MHz | 1,842.68 | 1,874.22 | +1.7% better |
| cublaslt.fp8 | TFLOPS | 158.42 | 162.41 | +2.5% better |
| cublaslt.fp8.avg_power | W | 53.73 | 55.49 | +3.3% worse |
| cublaslt.fp8.efficiency | TFLOPS/W | 2.95 | 2.93 | -0.7% |
| cublaslt.fp8.avg_sm_clock | MHz | 1,866.93 | 1,898.61 | +1.7% better |
| cublaslt.nvfp4 | TFLOPS | 288.44 | 301.92 | +4.7% better |
| cublaslt.nvfp4.avg_power | W | 46.90 | 51.72 | +10.3% worse |
| cublaslt.nvfp4.efficiency | TFLOPS/W | 6.15 | 5.84 | -5.1% worse |
| cublaslt.nvfp4.avg_sm_clock | MHz | 1,710.60 | 1,786.55 | +4.4% better |
| tensorrt_rtx.fp16 | TFLOPS | 33.70 | 32.81 | -2.7% worse |
| tensorrt_rtx.fp16.avg_power | W | 47.67 | 43.69 | -8.4% better |
| tensorrt_rtx.fp16.efficiency | TFLOPS/W | 0.71 | 0.75 | +6.2% better |
| tensorrt_rtx.fp16.avg_sm_clock | MHz | 2,405.65 | 2,413.48 | +0.3% |
| tensorrt_rtx.bf16 | TFLOPS | 33.97 | 31.67 | -6.8% worse |
| tensorrt_rtx.bf16.avg_power | W | 48.59 | 43.35 | -10.8% better |
| tensorrt_rtx.bf16.efficiency | TFLOPS/W | 0.70 | 0.73 | +4.5% better |
| tensorrt_rtx.bf16.avg_sm_clock | MHz | 2,409.62 | 2,424.09 | +0.6% |
| tensorrt_rtx.fp8 | TFLOPS | 77.79 | 82.10 | +5.6% better |
| tensorrt_rtx.fp8.avg_power | W | 49.21 | 54.61 | +11.0% worse |
| tensorrt_rtx.fp8.efficiency | TFLOPS/W | 1.58 | 1.50 | -4.9% worse |
| tensorrt_rtx.fp8.avg_sm_clock | MHz | 1,757.54 | 1,925.65 | +9.6% better |
| tensorrt_rtx.nvfp4 | TFLOPS | 32.14 | 32.32 | +0.6% |
| tensorrt_rtx.nvfp4.avg_power | W | 41.71 | 41.70 | -0.0% |
| tensorrt_rtx.nvfp4.efficiency | TFLOPS/W | 0.77 | 0.78 | +0.6% |
| tensorrt_rtx.nvfp4.avg_sm_clock | MHz | 2,370.44 | 2,389.90 | +0.8% |
| tensorrt_rtx.fp16_sparse | TFLOPS | 33.00 | 32.12 | -2.7% worse |
| tensorrt_rtx.fp16_sparse.avg_power | W | 41.97 | 39.06 | -6.9% better |
| tensorrt_rtx.fp16_sparse.efficiency | TFLOPS/W | 0.79 | 0.82 | +4.6% better |
| tensorrt_rtx.fp16_sparse.avg_sm_clock | MHz | 2,399.76 | 2,415.78 | +0.7% |
| tensorrt_rtx.fp8_sparse | TFLOPS | 79.93 | 81.50 | +2.0% better |
| tensorrt_rtx.fp8_sparse.avg_power | W | 50.08 | 54.90 | +9.6% worse |
| tensorrt_rtx.fp8_sparse.efficiency | TFLOPS/W | 1.60 | 1.48 | -7.0% worse |
| tensorrt_rtx.fp8_sparse.avg_sm_clock | MHz | 1,922.48 | 2,029.92 | +5.6% better |
| tensorrt.fp16 | TFLOPS | 78.13 | 82.94 | +6.2% better |
| tensorrt.fp16.avg_power | W | 51.61 | 59.24 | +14.8% worse |
| tensorrt.fp16.efficiency | TFLOPS/W | 1.51 | 1.40 | -7.5% worse |
| tensorrt.fp16.avg_sm_clock | MHz | 1,810.17 | 1,924.83 | +6.3% better |
| tensorrt.bf16 | TFLOPS | 80.84 | 81.49 | +0.8% |
| tensorrt.bf16.avg_power | W | 50.36 | 49.42 | -1.9% better |
| tensorrt.bf16.efficiency | TFLOPS/W | 1.61 | 1.65 | +2.7% better |
| tensorrt.bf16.avg_sm_clock | MHz | 1,809.90 | 1,804.50 | -0.3% |
| tensorrt.fp8 | TFLOPS | 138.58 | 139.25 | +0.5% |
| tensorrt.fp8.avg_power | W | 54.42 | 55.97 | +2.8% worse |
| tensorrt.fp8.efficiency | TFLOPS/W | 2.55 | 2.49 | -2.3% worse |
| tensorrt.fp8.avg_sm_clock | MHz | 1,798.07 | 1,832.83 | +1.9% better |
| tensorrt.nvfp4 | TFLOPS | 65.83 | 68.41 | +3.9% better |
| tensorrt.nvfp4.avg_power | W | 55.68 | 58.73 | +5.5% worse |
| tensorrt.nvfp4.efficiency | TFLOPS/W | 1.18 | 1.16 | -1.5% worse |
| tensorrt.nvfp4.avg_sm_clock | MHz | 1,970.67 | 2,053.58 | +4.2% better |
| tensorrt.fp16_sparse | TFLOPS | 85.66 | 89.12 | +4.0% better |
| tensorrt.fp16_sparse.avg_power | W | 51.62 | 54.61 | +5.8% worse |
| tensorrt.fp16_sparse.efficiency | TFLOPS/W | 1.66 | 1.63 | -1.7% worse |
| tensorrt.fp16_sparse.avg_sm_clock | MHz | 1,939.63 | 1,979.32 | +2.0% better |
| tensorrt.fp8_sparse | TFLOPS | 185.02 | 189.82 | +2.6% better |
| tensorrt.fp8_sparse.avg_power | W | 57.38 | 60.01 | +4.6% worse |
| tensorrt.fp8_sparse.efficiency | TFLOPS/W | 3.22 | 3.16 | -1.9% worse |
| tensorrt.fp8_sparse.avg_sm_clock | MHz | 2,035.97 | 2,083.56 | +2.3% better |
| cutlass.nvfp4 | TFLOPS | 108.21 | 106.82 | -1.3% worse |
| cutlass.nvfp4.avg_power | W | 25.83 | 24.60 | -4.8% better |
| cutlass.nvfp4.efficiency | TFLOPS/W | 4.19 | 4.34 | +3.7% better |
| cutlass.nvfp4.avg_sm_clock | MHz | 2,362.68 | 2,362.15 | -0.0% |
| cutlass.mxfp4 | TFLOPS | 105.78 | 115.66 | +9.3% better |
| cutlass.mxfp4.avg_power | W | 29.47 | 28.35 | -3.8% better |
| cutlass.mxfp4.efficiency | TFLOPS/W | 3.59 | 4.08 | +13.7% better |
| cutlass.mxfp4.avg_sm_clock | MHz | 2,368.53 | 2,368.50 | -0.0% |
| cutlass.mxfp8 | TFLOPS | 49.07 | 45.99 | -6.3% worse |
| cutlass.mxfp8.avg_power | W | 23.75 | 22.23 | -6.4% better |
| cutlass.mxfp8.efficiency | TFLOPS/W | 2.07 | 2.07 | +0.1% |
| cutlass.mxfp8.avg_sm_clock | MHz | 2,348.24 | 2,348.54 | +0.0% |
| cutlass.fp8_blockwise | TFLOPS | 52.06 | 49.83 | -4.3% worse |
| cutlass.fp8_blockwise.avg_power | W | 24.99 | 23.87 | -4.5% better |
| cutlass.fp8_blockwise.efficiency | TFLOPS/W | 2.08 | 2.09 | +0.2% |
| cutlass.fp8_blockwise.avg_sm_clock | MHz | 2,347.98 | 2,350.58 | +0.1% |
| cutlass.fp4_sparse | TFLOPS | 93.58 | 92.81 | -0.8% |
| cutlass.fp4_sparse.avg_power | W | 35.80 | 35.51 | -0.8% |
| cutlass.fp4_sparse.efficiency | TFLOPS/W | 2.61 | 2.61 | -0.0% |
| cutlass.fp4_sparse.avg_sm_clock | MHz | 2,381.36 | 2,396.18 | +0.6% |
| cutlass.fp8_sparse | TFLOPS | 57.82 | 60.73 | +5.0% better |
| cutlass.fp8_sparse.avg_power | W | 24.58 | 23.84 | -3.0% better |
| cutlass.fp8_sparse.efficiency | TFLOPS/W | 2.35 | 2.55 | +8.3% better |
| cutlass.fp8_sparse.avg_sm_clock | MHz | 2,352.18 | 2,351.39 | -0.0% |
| disk.seq_write | MB/s | - | 280.01 |  |
| disk.seq_read | MB/s | - | 2,135.58 |  |
| disk.rand4k_write_qd1 | IOPS | - | 83.72 |  |
| disk.rand4k_write_qd1_latency | ms | - | 11.94 |  |
| disk.rand4k_read_qd1 | IOPS | - | 13,361.37 |  |
| disk.rand4k_read_qd1_latency | ms | - | 0.07 |  |
| disk.rand4k_read_qd8 | IOPS | - | 58,492.45 |  |

### Telemetry per phase

| phase | measure | bbaum-pc-7 linux 2026-11-18 nixos-curiosity-perf-ac | bbaum-pc-7 linux 2026-12-28 baseline-performance-2 | change |
|---|---:|---:|---:|---:|
| idle | avg_gpu_power_w | 4.1 | 2.6 | -36.3% better |
| idle | peak_gpu_power_w | 4.7 | 2.8 | -40.8% better |
| idle | avg_gpu_sm_clock_mhz | 2,353.9 | 2,340.0 | -0.6% |
| idle | avg_gpu_clock_mhz | 2,353.9 | 2,340.0 | -0.6% |
| idle | peak_gpu_temp_c | 50.0 | 42.0 | -16.0% better |
| idle | peak_soc_temp_c | 52.8 | 44.7 | -15.3% better |
| idle | peak_thermal_c | 52.8 | 44.7 | -15.3% better |
| idle | avg_cpu_util_pct | 2.4 | 0.3 | -86.4% worse |
| idle | avg_cpu_freq_mhz | 3,406.0 | 3,406.0 | +0.0% |
| idle | peak_ram_used_gb | 24.7 | 5.7 | -77.1% better |
| idle | gpu_energy_wh | 0.0104 | 0.0058 | -44.2% better |
| cpu | avg_gpu_power_w | 4.7 | 4.0 | -13.1% better |
| cpu | peak_gpu_power_w | 5.9 | 4.8 | -18.9% better |
| cpu | avg_gpu_sm_clock_mhz | 2,271.4 | 2,297.1 | +1.1% better |
| cpu | avg_gpu_clock_mhz | 2,271.4 | 2,297.1 | +1.1% better |
| cpu | peak_gpu_temp_c | 67.0 | 62.0 | -7.5% better |
| cpu | peak_soc_temp_c | 89.3 | 98.5 | +10.3% worse |
| cpu | peak_thermal_c | 89.3 | 98.5 | +10.3% worse |
| cpu | avg_cpu_util_pct | 81.0 | 80.0 | -1.2% worse |
| cpu | avg_cpu_freq_mhz | 3,406.0 | 3,406.0 | +0.0% |
| cpu | peak_ram_used_gb | 27.6 | 8.6 | -68.9% better |
| cpu | gpu_energy_wh | 0.1525 | 0.1339 | -12.2% better |
| gpu | avg_gpu_power_w | 60.7 | 61.1 | +0.6% |
| gpu | peak_gpu_power_w | 74.3 | 73.8 | -0.6% |
| gpu | avg_gpu_sm_clock_mhz | 2,519.3 | 2,528.1 | +0.3% |
| gpu | avg_gpu_clock_mhz | 2,519.3 | 2,528.1 | +0.3% |
| gpu | peak_gpu_temp_c | 78.0 | 75.0 | -3.8% better |
| gpu | peak_soc_temp_c | 85.7 | 87.9 | +2.6% worse |
| gpu | peak_thermal_c | 85.7 | 87.9 | +2.6% worse |
| gpu | avg_cpu_util_pct | 5.6 | 5.3 | -3.8% worse |
| gpu | avg_cpu_freq_mhz | 3,406.0 | 3,406.0 | +0.0% |
| gpu | peak_ram_used_gb | 24.9 | 6.0 | -76.1% better |
| gpu | gpu_energy_wh | 1.3747 | 1.3805 | +0.4% |
| tensor | avg_gpu_power_w | 59.7 | 60.6 | +1.6% worse |
| tensor | peak_gpu_power_w | 70.4 | 71.5 | +1.5% worse |
| tensor | avg_gpu_sm_clock_mhz | 2,489.6 | 2,514.3 | +1.0% |
| tensor | avg_gpu_clock_mhz | 2,489.6 | 2,514.3 | +1.0% |
| tensor | peak_gpu_temp_c | 81.0 | 77.0 | -4.9% better |
| tensor | peak_soc_temp_c | 76.7 | 88.7 | +15.6% worse |
| tensor | peak_thermal_c | 76.7 | 88.7 | +15.6% worse |
| tensor | avg_cpu_util_pct | 5.6 | 5.3 | -4.9% worse |
| tensor | avg_cpu_freq_mhz | 3,406.0 | 3,406.0 | +0.0% |
| tensor | peak_ram_used_gb | 24.9 | 6.0 | -76.1% better |
| tensor | gpu_energy_wh | 1.7485 | 1.7587 | +0.6% |
| cublaslt | avg_gpu_power_w | 51.9 | 54.7 | +5.5% worse |
| cublaslt | peak_gpu_power_w | 61.9 | 65.6 | +6.0% worse |
| cublaslt | avg_gpu_sm_clock_mhz | 1,899.3 | 1,953.7 | +2.9% better |
| cublaslt | avg_gpu_clock_mhz | 1,899.3 | 1,953.7 | +2.9% better |
| cublaslt | peak_gpu_temp_c | 83.0 | 80.0 | -3.6% better |
| cublaslt | peak_soc_temp_c | 82.7 | 89.0 | +7.6% worse |
| cublaslt | peak_thermal_c | 82.7 | 89.0 | +7.6% worse |
| cublaslt | avg_cpu_util_pct | 5.6 | 5.3 | -6.0% worse |
| cublaslt | avg_cpu_freq_mhz | 3,406.0 | 3,406.0 | +0.0% |
| cublaslt | peak_ram_used_gb | 26.1 | 7.3 | -72.1% better |
| cublaslt | gpu_energy_wh | 2.5860 | 2.6680 | +3.2% worse |
| tensorrt_rtx | avg_gpu_power_w | 45.0 | 43.1 | -4.1% better |
| tensorrt_rtx | peak_gpu_power_w | 51.5 | 55.9 | +8.5% worse |
| tensorrt_rtx | avg_gpu_sm_clock_mhz | 2,301.8 | 2,336.9 | +1.5% better |
| tensorrt_rtx | avg_gpu_clock_mhz | 2,301.8 | 2,336.9 | +1.5% better |
| tensorrt_rtx | peak_gpu_temp_c | 81.0 | 77.0 | -4.9% better |
| tensorrt_rtx | peak_soc_temp_c | 87.3 | 91.6 | +4.9% worse |
| tensorrt_rtx | peak_thermal_c | 87.3 | 91.6 | +4.9% worse |
| tensorrt_rtx | avg_cpu_util_pct | 6.1 | 5.5 | -9.6% worse |
| tensorrt_rtx | avg_cpu_freq_mhz | 3,406.0 | 3,406.0 | +0.0% |
| tensorrt_rtx | peak_ram_used_gb | 25.9 | 7.1 | -72.8% better |
| tensorrt_rtx | gpu_energy_wh | 2.4156 | 2.3630 | -2.2% better |
| tensorrt | avg_gpu_power_w | 47.8 | 50.0 | +4.5% worse |
| tensorrt | peak_gpu_power_w | 66.0 | 66.5 | +0.7% |
| tensorrt | avg_gpu_sm_clock_mhz | 2,040.4 | 2,079.6 | +1.9% better |
| tensorrt | avg_gpu_clock_mhz | 2,040.4 | 2,079.6 | +1.9% better |
| tensorrt | peak_gpu_temp_c | 82.0 | 80.0 | -2.4% better |
| tensorrt | peak_soc_temp_c | 89.1 | 92.3 | +3.6% worse |
| tensorrt | peak_thermal_c | 89.1 | 92.3 | +3.6% worse |
| tensorrt | avg_cpu_util_pct | 5.0 | 5.6 | +12.1% better |
| tensorrt | avg_cpu_freq_mhz | 3,406.0 | 3,406.0 | +0.0% |
| tensorrt | peak_ram_used_gb | 28.9 | 10.5 | -63.5% better |
| tensorrt | gpu_energy_wh | 2.1171 | 2.1698 | +2.5% worse |
| cutlass | avg_gpu_power_w | 26.8 | 25.7 | -4.1% better |
| cutlass | peak_gpu_power_w | 50.0 | 50.8 | +1.7% worse |
| cutlass | avg_gpu_sm_clock_mhz | 2,359.0 | 2,360.5 | +0.1% |
| cutlass | avg_gpu_clock_mhz | 2,359.0 | 2,360.5 | +0.1% |
| cutlass | peak_gpu_temp_c | 78.0 | 74.0 | -5.1% better |
| cutlass | peak_soc_temp_c | 85.6 | 88.3 | +3.2% worse |
| cutlass | peak_thermal_c | 85.6 | 88.3 | +3.2% worse |
| cutlass | avg_cpu_util_pct | 6.6 | 5.4 | -18.9% worse |
| cutlass | avg_cpu_freq_mhz | 3,406.0 | 3,406.0 | +0.0% |
| cutlass | peak_ram_used_gb | 29.7 | 7.4 | -75.1% better |
| cutlass | gpu_energy_wh | 4.8568 | 4.6253 | -4.8% better |
| whole run | avg_gpu_power_w | 34.9 | 32.7 | -6.2% better |
| whole run | peak_gpu_power_w | 74.3 | 73.8 | -0.6% |
| whole run | avg_gpu_sm_clock_mhz | 2,277.5 | 2,300.3 | +1.0% |
| whole run | avg_gpu_clock_mhz | 2,277.5 | 2,300.3 | +1.0% |
| whole run | peak_gpu_temp_c | 83.0 | 80.0 | -3.6% better |
| whole run | peak_soc_temp_c | 89.3 | 98.5 | +10.3% worse |
| whole run | peak_thermal_c | 89.3 | 98.5 | +10.3% worse |
| whole run | avg_cpu_util_pct | 11.3 | 10.1 | -10.5% worse |
| whole run | avg_cpu_freq_mhz | 3,406.0 | 3,406.0 | +0.0% |
| whole run | peak_ram_used_gb | 29.7 | 10.5 | -64.5% better |
| whole run | gpu_energy_wh | 15.5213 | 15.4131 | -0.7% |
