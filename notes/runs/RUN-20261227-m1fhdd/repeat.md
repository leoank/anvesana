# bbaum-pc-7 linux 2026-12-28 baseline-performance-1 vs bbaum-pc-7 linux 2026-12-28 baseline-performance-2

- bbaum-pc-7_2026-12-28_183447_linux_baseline-performance-1 is partial
- bbaum-pc-7_2026-12-28_191638_linux_baseline-performance-2 is partial

### System

|  | bbaum-pc-7 linux 2026-12-28 baseline-performance-1 | bbaum-pc-7 linux 2026-12-28 baseline-performance-2 |
|---|---:|---:|
| run | bbaum-pc-7_2026-12-28_183447_linux_baseline-performance-1 | bbaum-pc-7_2026-12-28_191638_linux_baseline-performance-2 |
| started | 2026-12-28T18:34:47+00:00 | 2026-12-28T19:16:38+00:00 |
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

| metric | unit | bbaum-pc-7 linux 2026-12-28 baseline-performance-1 | bbaum-pc-7 linux 2026-12-28 baseline-performance-2 | change |
|---|---:|---:|---:|---:|
| cpu.math_mops | MOps/s | 1,727.69 | 1,744.12 | +1.0% |
| cpu.math_mops_1core | MOps/s | 137.35 | 136.67 | -0.5% |
| cpu.fp64_gemm | GFLOPS | 409.29 | 412.80 | +0.9% |
| cpu.mem_copy_bandwidth | GB/s | 156.29 | 156.70 | +0.3% |
| cpu.mem_copy_bandwidth_1core | GB/s | 47.01 | 47.98 | +2.1% better |
| gpu.mem_copy_bandwidth | GB/s | 250.83 | 251.48 | +0.3% |
| gpu.fp32_fma | TFLOPS | 29.58 | 29.58 | -0.0% |
| gpu.fp32_fma.avg_power | W | 68.52 | 69.57 | +1.5% worse |
| gpu.fp32_fma.efficiency | TFLOPS/W | 0.43 | 0.43 | -1.5% worse |
| gpu.fp32_fma.avg_sm_clock | MHz | 2,526.94 | 2,514.69 | -0.5% |
| gpu.fp16_mma_legacy | TFLOPS | 124.07 | 123.24 | -0.7% |
| gpu.fp16_mma_legacy.avg_power | W | 55.40 | 55.71 | +0.6% |
| gpu.fp16_mma_legacy.efficiency | TFLOPS/W | 2.24 | 2.21 | -1.2% worse |
| gpu.fp16_mma_legacy.avg_sm_clock | MHz | 2,561.00 | 2,535.00 | -1.0% worse |
| tensor.fp16 | TFLOPS | 125.85 | 125.80 | -0.0% |
| tensor.fp16.avg_power | W | 62.41 | 62.48 | +0.1% |
| tensor.fp16.efficiency | TFLOPS/W | 2.02 | 2.01 | -0.2% |
| tensor.fp16.avg_sm_clock | MHz | 2,561.00 | 2,554.67 | -0.2% |
| tensor.fp16_f16acc | TFLOPS | 125.95 | 125.90 | -0.0% |
| tensor.fp16_f16acc.avg_power | W | 50.20 | 50.43 | +0.5% |
| tensor.fp16_f16acc.efficiency | TFLOPS/W | 2.51 | 2.50 | -0.5% |
| tensor.fp16_f16acc.avg_sm_clock | MHz | 2,561.00 | 2,561.00 | +0.0% |
| tensor.bf16 | TFLOPS | 125.92 | 125.89 | -0.0% |
| tensor.bf16.avg_power | W | 52.13 | 52.44 | +0.6% |
| tensor.bf16.efficiency | TFLOPS/W | 2.42 | 2.40 | -0.6% |
| tensor.bf16.avg_sm_clock | MHz | 2,561.00 | 2,561.00 | +0.0% |
| tensor.fp8 | TFLOPS | 249.04 | 248.95 | -0.0% |
| tensor.fp8.avg_power | W | 67.59 | 67.93 | +0.5% |
| tensor.fp8.efficiency | TFLOPS/W | 3.68 | 3.66 | -0.5% |
| tensor.fp8.avg_sm_clock | MHz | 2,528.00 | 2,528.00 | +0.0% |
| tensor.nvfp4 | TFLOPS | 492.51 | 490.97 | -0.3% |
| tensor.nvfp4.avg_power | W | 65.52 | 64.22 | -2.0% better |
| tensor.nvfp4.efficiency | TFLOPS/W | 7.52 | 7.64 | +1.7% better |
| tensor.nvfp4.avg_sm_clock | MHz | 2,501.47 | 2,495.78 | -0.2% |
| tensor.mxfp4 | TFLOPS | 492.94 | 491.81 | -0.2% |
| tensor.mxfp4.avg_power | W | 64.09 | 63.33 | -1.2% better |
| tensor.mxfp4.efficiency | TFLOPS/W | 7.69 | 7.77 | +1.0% |
| tensor.mxfp4.avg_sm_clock | MHz | 2,506.98 | 2,502.00 | -0.2% |
| tensor.fp16_sparse | TFLOPS | 246.91 | 246.24 | -0.3% |
| tensor.fp16_sparse.avg_power | W | 64.16 | 63.22 | -1.5% better |
| tensor.fp16_sparse.efficiency | TFLOPS/W | 3.85 | 3.89 | +1.2% better |
| tensor.fp16_sparse.avg_sm_clock | MHz | 2,509.00 | 2,502.00 | -0.3% |
| tensor.fp8_sparse | TFLOPS | 489.72 | 488.12 | -0.3% |
| tensor.fp8_sparse.avg_power | W | 64.18 | 63.33 | -1.3% better |
| tensor.fp8_sparse.efficiency | TFLOPS/W | 7.63 | 7.71 | +1.0% better |
| tensor.fp8_sparse.avg_sm_clock | MHz | 2,489.00 | 2,482.05 | -0.3% |
| tensor.nvfp4_sparse | TFLOPS | 966.42 | 963.32 | -0.3% |
| tensor.nvfp4_sparse.avg_power | W | 63.85 | 63.24 | -1.0% |
| tensor.nvfp4_sparse.efficiency | TFLOPS/W | 15.14 | 15.23 | +0.6% |
| tensor.nvfp4_sparse.avg_sm_clock | MHz | 2,462.89 | 2,454.05 | -0.4% |
| cublaslt.fp32 | TFLOPS | 13.76 | 13.67 | -0.6% |
| cublaslt.fp32.avg_power | W | 59.21 | 58.93 | -0.5% |
| cublaslt.fp32.efficiency | TFLOPS/W | 0.23 | 0.23 | -0.2% |
| cublaslt.fp32.avg_sm_clock | MHz | 2,005.10 | 2,002.99 | -0.1% |
| cublaslt.tf32 | TFLOPS | 44.91 | 46.10 | +2.6% better |
| cublaslt.tf32.avg_power | W | 53.92 | 54.21 | +0.5% |
| cublaslt.tf32.efficiency | TFLOPS/W | 0.83 | 0.85 | +2.1% better |
| cublaslt.tf32.avg_sm_clock | MHz | 1,997.49 | 2,005.85 | +0.4% |
| cublaslt.fp16 | TFLOPS | 80.43 | 79.90 | -0.7% |
| cublaslt.fp16.avg_power | W | 54.67 | 53.21 | -2.7% better |
| cublaslt.fp16.efficiency | TFLOPS/W | 1.47 | 1.50 | +2.1% better |
| cublaslt.fp16.avg_sm_clock | MHz | 1,906.73 | 1,870.92 | -1.9% worse |
| cublaslt.bf16 | TFLOPS | 80.23 | 83.28 | +3.8% better |
| cublaslt.bf16.avg_power | W | 54.43 | 54.12 | -0.6% |
| cublaslt.bf16.efficiency | TFLOPS/W | 1.47 | 1.54 | +4.4% better |
| cublaslt.bf16.avg_sm_clock | MHz | 1,937.96 | 1,874.22 | -3.3% worse |
| cublaslt.fp8 | TFLOPS | 162.60 | 162.41 | -0.1% |
| cublaslt.fp8.avg_power | W | 55.56 | 55.49 | -0.1% |
| cublaslt.fp8.efficiency | TFLOPS/W | 2.93 | 2.93 | -0.0% |
| cublaslt.fp8.avg_sm_clock | MHz | 1,917.12 | 1,898.61 | -1.0% |
| cublaslt.nvfp4 | TFLOPS | 304.11 | 301.92 | -0.7% |
| cublaslt.nvfp4.avg_power | W | 56.81 | 51.72 | -9.0% better |
| cublaslt.nvfp4.efficiency | TFLOPS/W | 5.35 | 5.84 | +9.0% better |
| cublaslt.nvfp4.avg_sm_clock | MHz | 1,901.71 | 1,786.55 | -6.1% worse |
| tensorrt_rtx.fp16 | TFLOPS | 33.26 | 32.81 | -1.4% worse |
| tensorrt_rtx.fp16.avg_power | W | 45.01 | 43.69 | -2.9% better |
| tensorrt_rtx.fp16.efficiency | TFLOPS/W | 0.74 | 0.75 | +1.6% better |
| tensorrt_rtx.fp16.avg_sm_clock | MHz | 2,420.57 | 2,413.48 | -0.3% |
| tensorrt_rtx.bf16 | TFLOPS | 32.11 | 31.67 | -1.4% worse |
| tensorrt_rtx.bf16.avg_power | W | 43.59 | 43.35 | -0.6% |
| tensorrt_rtx.bf16.efficiency | TFLOPS/W | 0.74 | 0.73 | -0.8% |
| tensorrt_rtx.bf16.avg_sm_clock | MHz | 2,424.54 | 2,424.09 | -0.0% |
| tensorrt_rtx.fp8 | TFLOPS | 81.07 | 82.10 | +1.3% better |
| tensorrt_rtx.fp8.avg_power | W | 55.18 | 54.61 | -1.0% better |
| tensorrt_rtx.fp8.efficiency | TFLOPS/W | 1.47 | 1.50 | +2.3% better |
| tensorrt_rtx.fp8.avg_sm_clock | MHz | 1,963.58 | 1,925.65 | -1.9% worse |
| tensorrt_rtx.nvfp4 | TFLOPS | 32.39 | 32.32 | -0.2% |
| tensorrt_rtx.nvfp4.avg_power | W | 40.84 | 41.70 | +2.1% worse |
| tensorrt_rtx.nvfp4.efficiency | TFLOPS/W | 0.79 | 0.78 | -2.3% worse |
| tensorrt_rtx.nvfp4.avg_sm_clock | MHz | 2,392.04 | 2,389.90 | -0.1% |
| tensorrt_rtx.fp16_sparse | TFLOPS | 32.51 | 32.12 | -1.2% worse |
| tensorrt_rtx.fp16_sparse.avg_power | W | 38.79 | 39.06 | +0.7% |
| tensorrt_rtx.fp16_sparse.efficiency | TFLOPS/W | 0.84 | 0.82 | -1.9% worse |
| tensorrt_rtx.fp16_sparse.avg_sm_clock | MHz | 2,415.78 | 2,415.78 | +0.0% |
| tensorrt_rtx.fp8_sparse | TFLOPS | 85.10 | 81.50 | -4.2% worse |
| tensorrt_rtx.fp8_sparse.avg_power | W | 55.61 | 54.90 | -1.3% better |
| tensorrt_rtx.fp8_sparse.efficiency | TFLOPS/W | 1.53 | 1.48 | -3.0% worse |
| tensorrt_rtx.fp8_sparse.avg_sm_clock | MHz | 2,033.07 | 2,029.92 | -0.2% |
| tensorrt.fp16 | TFLOPS | 81.96 | 82.94 | +1.2% better |
| tensorrt.fp16.avg_power | W | 56.62 | 59.24 | +4.6% worse |
| tensorrt.fp16.efficiency | TFLOPS/W | 1.45 | 1.40 | -3.3% worse |
| tensorrt.fp16.avg_sm_clock | MHz | 1,903.52 | 1,924.83 | +1.1% better |
| tensorrt.bf16 | TFLOPS | 87.42 | 81.49 | -6.8% worse |
| tensorrt.bf16.avg_power | W | 57.49 | 49.42 | -14.0% better |
| tensorrt.bf16.efficiency | TFLOPS/W | 1.52 | 1.65 | +8.4% better |
| tensorrt.bf16.avg_sm_clock | MHz | 1,948.60 | 1,804.50 | -7.4% worse |
| tensorrt.fp8 | TFLOPS | 148.08 | 139.25 | -6.0% worse |
| tensorrt.fp8.avg_power | W | 61.70 | 55.97 | -9.3% better |
| tensorrt.fp8.efficiency | TFLOPS/W | 2.40 | 2.49 | +3.7% better |
| tensorrt.fp8.avg_sm_clock | MHz | 1,946.44 | 1,832.83 | -5.8% worse |
| tensorrt.nvfp4 | TFLOPS | 70.10 | 68.41 | -2.4% worse |
| tensorrt.nvfp4.avg_power | W | 60.82 | 58.73 | -3.4% better |
| tensorrt.nvfp4.efficiency | TFLOPS/W | 1.15 | 1.16 | +1.1% better |
| tensorrt.nvfp4.avg_sm_clock | MHz | 2,081.80 | 2,053.58 | -1.4% worse |
| tensorrt.fp16_sparse | TFLOPS | 84.77 | 89.12 | +5.1% better |
| tensorrt.fp16_sparse.avg_power | W | 57.33 | 54.61 | -4.7% better |
| tensorrt.fp16_sparse.efficiency | TFLOPS/W | 1.48 | 1.63 | +10.4% better |
| tensorrt.fp16_sparse.avg_sm_clock | MHz | 1,955.48 | 1,979.32 | +1.2% better |
| tensorrt.fp8_sparse | TFLOPS | 195.27 | 189.82 | -2.8% worse |
| tensorrt.fp8_sparse.avg_power | W | 63.72 | 60.01 | -5.8% better |
| tensorrt.fp8_sparse.efficiency | TFLOPS/W | 3.06 | 3.16 | +3.2% better |
| tensorrt.fp8_sparse.avg_sm_clock | MHz | 2,122.40 | 2,083.56 | -1.8% worse |
| cutlass.nvfp4 | TFLOPS | 114.75 | 106.82 | -6.9% worse |
| cutlass.nvfp4.avg_power | W | 24.36 | 24.60 | +1.0% |
| cutlass.nvfp4.efficiency | TFLOPS/W | 4.71 | 4.34 | -7.8% worse |
| cutlass.nvfp4.avg_sm_clock | MHz | 2,363.18 | 2,362.15 | -0.0% |
| cutlass.mxfp4 | TFLOPS | 117.45 | 115.66 | -1.5% worse |
| cutlass.mxfp4.avg_power | W | 27.84 | 28.35 | +1.9% worse |
| cutlass.mxfp4.efficiency | TFLOPS/W | 4.22 | 4.08 | -3.3% worse |
| cutlass.mxfp4.avg_sm_clock | MHz | 2,368.30 | 2,368.50 | +0.0% |
| cutlass.mxfp8 | TFLOPS | 46.95 | 45.99 | -2.0% worse |
| cutlass.mxfp8.avg_power | W | 21.91 | 22.23 | +1.5% worse |
| cutlass.mxfp8.efficiency | TFLOPS/W | 2.14 | 2.07 | -3.5% worse |
| cutlass.mxfp8.avg_sm_clock | MHz | 2,348.45 | 2,348.54 | +0.0% |
| cutlass.fp8_blockwise | TFLOPS | 49.08 | 49.83 | +1.5% better |
| cutlass.fp8_blockwise.avg_power | W | 23.26 | 23.87 | +2.6% worse |
| cutlass.fp8_blockwise.efficiency | TFLOPS/W | 2.11 | 2.09 | -1.1% worse |
| cutlass.fp8_blockwise.avg_sm_clock | MHz | 2,350.97 | 2,350.58 | -0.0% |
| cutlass.fp4_sparse | TFLOPS | 93.08 | 92.81 | -0.3% |
| cutlass.fp4_sparse.avg_power | W | 35.09 | 35.51 | +1.2% worse |
| cutlass.fp4_sparse.efficiency | TFLOPS/W | 2.65 | 2.61 | -1.5% worse |
| cutlass.fp4_sparse.avg_sm_clock | MHz | 2,392.33 | 2,396.18 | +0.2% |
| cutlass.fp8_sparse | TFLOPS | 58.64 | 60.73 | +3.6% better |
| cutlass.fp8_sparse.avg_power | W | 23.65 | 23.84 | +0.8% |
| cutlass.fp8_sparse.efficiency | TFLOPS/W | 2.48 | 2.55 | +2.7% better |
| cutlass.fp8_sparse.avg_sm_clock | MHz | 2,354.10 | 2,351.39 | -0.1% |
| disk.seq_write | MB/s | 281.28 | 280.01 | -0.5% |
| disk.seq_read | MB/s | 2,120.46 | 2,135.58 | +0.7% |
| disk.rand4k_write_qd1 | IOPS | 83.31 | 83.72 | +0.5% |
| disk.rand4k_write_qd1_latency | ms | 12.00 | 11.94 | -0.5% |
| disk.rand4k_read_qd1 | IOPS | 15,862.12 | 13,361.37 | -15.8% worse |
| disk.rand4k_read_qd1_latency | ms | 0.06 | 0.07 | +18.7% worse |
| disk.rand4k_read_qd8 | IOPS | 58,577.23 | 58,492.45 | -0.1% |

### Telemetry per phase

| phase | measure | bbaum-pc-7 linux 2026-12-28 baseline-performance-1 | bbaum-pc-7 linux 2026-12-28 baseline-performance-2 | change |
|---|---:|---:|---:|---:|
| idle | avg_gpu_power_w | 2.7 | 2.6 | -1.5% better |
| idle | peak_gpu_power_w | 2.9 | 2.8 | -3.2% better |
| idle | avg_gpu_sm_clock_mhz | 2,340.0 | 2,340.0 | +0.0% |
| idle | avg_gpu_clock_mhz | 2,340.0 | 2,340.0 | +0.0% |
| idle | peak_gpu_temp_c | 43.0 | 42.0 | -2.3% better |
| idle | peak_soc_temp_c | 45.7 | 44.7 | -2.2% better |
| idle | peak_thermal_c | 45.7 | 44.7 | -2.2% better |
| idle | avg_cpu_util_pct | 0.4 | 0.3 | -23.3% worse |
| idle | avg_cpu_freq_mhz | 3,406.0 | 3,406.0 | +0.0% |
| idle | peak_ram_used_gb | 5.7 | 5.7 | +0.0% |
| idle | gpu_energy_wh | 0.0059 | 0.0058 | -1.7% better |
| cpu | avg_gpu_power_w | 4.0 | 4.0 | +1.0% worse |
| cpu | peak_gpu_power_w | 4.7 | 4.8 | +3.0% worse |
| cpu | avg_gpu_sm_clock_mhz | 2,299.1 | 2,297.1 | -0.1% |
| cpu | avg_gpu_clock_mhz | 2,299.1 | 2,297.1 | -0.1% |
| cpu | peak_gpu_temp_c | 61.0 | 62.0 | +1.6% worse |
| cpu | peak_soc_temp_c | 98.3 | 98.5 | +0.2% |
| cpu | peak_thermal_c | 98.3 | 98.5 | +0.2% |
| cpu | avg_cpu_util_pct | 81.6 | 80.0 | -2.0% worse |
| cpu | avg_cpu_freq_mhz | 3,406.0 | 3,406.0 | +0.0% |
| cpu | peak_ram_used_gb | 8.6 | 8.6 | -0.5% |
| cpu | gpu_energy_wh | 0.1327 | 0.1339 | +0.9% |
| gpu | avg_gpu_power_w | 60.5 | 61.1 | +1.0% worse |
| gpu | peak_gpu_power_w | 71.8 | 73.8 | +2.8% worse |
| gpu | avg_gpu_sm_clock_mhz | 2,547.3 | 2,528.1 | -0.8% |
| gpu | avg_gpu_clock_mhz | 2,547.3 | 2,528.1 | -0.8% |
| gpu | peak_gpu_temp_c | 72.0 | 75.0 | +4.2% worse |
| gpu | peak_soc_temp_c | 85.0 | 87.9 | +3.4% worse |
| gpu | peak_thermal_c | 85.0 | 87.9 | +3.4% worse |
| gpu | avg_cpu_util_pct | 5.4 | 5.3 | -1.7% worse |
| gpu | avg_cpu_freq_mhz | 3,406.0 | 3,406.0 | +0.0% |
| gpu | peak_ram_used_gb | 6.0 | 6.0 | -0.5% |
| gpu | gpu_energy_wh | 1.3504 | 1.3805 | +2.2% worse |
| tensor | avg_gpu_power_w | 60.7 | 60.6 | -0.1% |
| tensor | peak_gpu_power_w | 73.6 | 71.5 | -2.9% better |
| tensor | avg_gpu_sm_clock_mhz | 2,518.7 | 2,514.3 | -0.2% |
| tensor | avg_gpu_clock_mhz | 2,518.7 | 2,514.3 | -0.2% |
| tensor | peak_gpu_temp_c | 75.0 | 77.0 | +2.7% worse |
| tensor | peak_soc_temp_c | 85.6 | 88.7 | +3.6% worse |
| tensor | peak_thermal_c | 85.6 | 88.7 | +3.6% worse |
| tensor | avg_cpu_util_pct | 5.3 | 5.3 | +0.6% |
| tensor | avg_cpu_freq_mhz | 3,406.0 | 3,406.0 | +0.0% |
| tensor | peak_ram_used_gb | 6.0 | 6.0 | +0.0% |
| tensor | gpu_energy_wh | 1.7774 | 1.7587 | -1.1% better |
| cublaslt | avg_gpu_power_w | 55.4 | 54.7 | -1.2% better |
| cublaslt | peak_gpu_power_w | 65.1 | 65.6 | +0.8% |
| cublaslt | avg_gpu_sm_clock_mhz | 1,979.2 | 1,953.7 | -1.3% worse |
| cublaslt | avg_gpu_clock_mhz | 1,979.2 | 1,953.7 | -1.3% worse |
| cublaslt | peak_gpu_temp_c | 76.0 | 80.0 | +5.3% worse |
| cublaslt | peak_soc_temp_c | 90.5 | 89.0 | -1.7% better |
| cublaslt | peak_thermal_c | 90.5 | 89.0 | -1.7% better |
| cublaslt | avg_cpu_util_pct | 5.3 | 5.3 | -0.6% |
| cublaslt | avg_cpu_freq_mhz | 3,406.0 | 3,406.0 | +0.0% |
| cublaslt | peak_ram_used_gb | 7.2 | 7.3 | +1.8% worse |
| cublaslt | gpu_energy_wh | 2.6996 | 2.6680 | -1.2% better |
| tensorrt_rtx | avg_gpu_power_w | 43.3 | 43.1 | -0.4% |
| tensorrt_rtx | peak_gpu_power_w | 56.3 | 55.9 | -0.7% |
| tensorrt_rtx | avg_gpu_sm_clock_mhz | 2,342.5 | 2,336.9 | -0.2% |
| tensorrt_rtx | avg_gpu_clock_mhz | 2,342.5 | 2,336.9 | -0.2% |
| tensorrt_rtx | peak_gpu_temp_c | 72.0 | 77.0 | +6.9% worse |
| tensorrt_rtx | peak_soc_temp_c | 89.9 | 91.6 | +1.9% worse |
| tensorrt_rtx | peak_thermal_c | 89.9 | 91.6 | +1.9% worse |
| tensorrt_rtx | avg_cpu_util_pct | 5.5 | 5.5 | -0.2% |
| tensorrt_rtx | avg_cpu_freq_mhz | 3,406.0 | 3,406.0 | +0.0% |
| tensorrt_rtx | peak_ram_used_gb | 7.2 | 7.1 | -2.4% better |
| tensorrt_rtx | gpu_energy_wh | 2.3617 | 2.3630 | +0.1% |
| tensorrt | avg_gpu_power_w | 51.7 | 50.0 | -3.4% better |
| tensorrt | peak_gpu_power_w | 65.5 | 66.5 | +1.4% worse |
| tensorrt | avg_gpu_sm_clock_mhz | 2,111.4 | 2,079.6 | -1.5% worse |
| tensorrt | avg_gpu_clock_mhz | 2,111.4 | 2,079.6 | -1.5% worse |
| tensorrt | peak_gpu_temp_c | 76.0 | 80.0 | +5.3% worse |
| tensorrt | peak_soc_temp_c | 90.6 | 92.3 | +1.9% worse |
| tensorrt | peak_thermal_c | 90.6 | 92.3 | +1.9% worse |
| tensorrt | avg_cpu_util_pct | 4.8 | 5.6 | +17.0% better |
| tensorrt | avg_cpu_freq_mhz | 3,406.0 | 3,406.0 | +0.0% |
| tensorrt | peak_ram_used_gb | 9.9 | 10.5 | +6.2% worse |
| tensorrt | gpu_energy_wh | 2.2617 | 2.1698 | -4.1% better |
| cutlass | avg_gpu_power_w | 25.3 | 25.7 | +1.6% worse |
| cutlass | peak_gpu_power_w | 51.0 | 50.8 | -0.4% |
| cutlass | avg_gpu_sm_clock_mhz | 2,361.3 | 2,360.5 | -0.0% |
| cutlass | avg_gpu_clock_mhz | 2,361.3 | 2,360.5 | -0.0% |
| cutlass | peak_gpu_temp_c | 71.0 | 74.0 | +4.2% worse |
| cutlass | peak_soc_temp_c | 87.6 | 88.3 | +0.8% |
| cutlass | peak_thermal_c | 87.6 | 88.3 | +0.8% |
| cutlass | avg_cpu_util_pct | 5.4 | 5.4 | +0.0% |
| cutlass | avg_cpu_freq_mhz | 3,406.0 | 3,406.0 | +0.0% |
| cutlass | peak_ram_used_gb | 7.4 | 7.4 | +0.0% |
| cutlass | gpu_energy_wh | 4.5459 | 4.6253 | +1.7% worse |
| disk | avg_gpu_power_w | 3.0 | 3.0 | +0.0% |
| disk | peak_gpu_power_w | 3.2 | 3.7 | +13.3% worse |
| disk | avg_gpu_sm_clock_mhz | 2,340.3 | 2,340.2 | -0.0% |
| disk | avg_gpu_clock_mhz | 2,340.3 | 2,340.2 | -0.0% |
| disk | peak_gpu_temp_c | 49.0 | 49.0 | +0.0% |
| disk | peak_soc_temp_c | 57.8 | 57.4 | -0.7% |
| disk | peak_thermal_c | 57.8 | 57.4 | -0.7% |
| disk | avg_cpu_util_pct | 1.6 | 1.7 | +5.5% better |
| disk | avg_cpu_freq_mhz | 3,406.0 | 3,406.0 | +0.0% |
| disk | peak_ram_used_gb | 5.7 | 5.7 | +0.2% |
| disk | gpu_energy_wh | 0.0606 | 0.0597 | -1.5% better |
| whole run | avg_gpu_power_w | 32.7 | 32.7 | -0.2% |
| whole run | peak_gpu_power_w | 73.6 | 73.8 | +0.3% |
| whole run | avg_gpu_sm_clock_mhz | 2,308.1 | 2,300.3 | -0.3% |
| whole run | avg_gpu_clock_mhz | 2,308.1 | 2,300.3 | -0.3% |
| whole run | peak_gpu_temp_c | 76.0 | 80.0 | +5.3% worse |
| whole run | peak_soc_temp_c | 98.3 | 98.5 | +0.2% |
| whole run | peak_thermal_c | 98.3 | 98.5 | +0.2% |
| whole run | avg_cpu_util_pct | 10.2 | 10.1 | -0.5% |
| whole run | avg_cpu_freq_mhz | 3,406.0 | 3,406.0 | +0.0% |
| whole run | peak_ram_used_gb | 9.9 | 10.5 | +6.2% worse |
| whole run | gpu_energy_wh | 15.4435 | 15.4131 | -0.2% |
