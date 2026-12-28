# bbaum-pc-7 linux 2026-12-28 baseline-performance-1 vs bbaum-pc-7 linux 2026-12-28 baseline-balanced

- bbaum-pc-7_2026-12-28_183447_linux_baseline-performance-1 is partial
- bbaum-pc-7_2026-12-28_190509_linux_baseline-balanced is partial

### System

|  | bbaum-pc-7 linux 2026-12-28 baseline-performance-1 | bbaum-pc-7 linux 2026-12-28 baseline-balanced |
|---|---:|---:|
| run | bbaum-pc-7_2026-12-28_183447_linux_baseline-performance-1 | bbaum-pc-7_2026-12-28_190509_linux_baseline-balanced |
| started | 2026-12-28T18:34:47+00:00 | 2026-12-28T19:05:09+00:00 |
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

| metric | unit | bbaum-pc-7 linux 2026-12-28 baseline-performance-1 | bbaum-pc-7 linux 2026-12-28 baseline-balanced | change |
|---|---:|---:|---:|---:|
| cpu.math_mops | MOps/s | 1,727.69 | 1,737.16 | +0.5% |
| cpu.math_mops_1core | MOps/s | 137.35 | 134.37 | -2.2% worse |
| cpu.fp64_gemm | GFLOPS | 409.29 | 408.84 | -0.1% |
| cpu.mem_copy_bandwidth | GB/s | 156.29 | 156.57 | +0.2% |
| cpu.mem_copy_bandwidth_1core | GB/s | 47.01 | 53.30 | +13.4% better |
| gpu.mem_copy_bandwidth | GB/s | 250.83 | - |  |
| gpu.fp32_fma | TFLOPS | 29.58 | - |  |
| gpu.fp32_fma.avg_power | W | 68.52 | - |  |
| gpu.fp32_fma.efficiency | TFLOPS/W | 0.43 | - |  |
| gpu.fp32_fma.avg_sm_clock | MHz | 2,526.94 | - |  |
| gpu.fp16_mma_legacy | TFLOPS | 124.07 | - |  |
| gpu.fp16_mma_legacy.avg_power | W | 55.40 | - |  |
| gpu.fp16_mma_legacy.efficiency | TFLOPS/W | 2.24 | - |  |
| gpu.fp16_mma_legacy.avg_sm_clock | MHz | 2,561.00 | - |  |
| tensor.fp16 | TFLOPS | 125.85 | - |  |
| tensor.fp16.avg_power | W | 62.41 | - |  |
| tensor.fp16.efficiency | TFLOPS/W | 2.02 | - |  |
| tensor.fp16.avg_sm_clock | MHz | 2,561.00 | - |  |
| tensor.fp16_f16acc | TFLOPS | 125.95 | - |  |
| tensor.fp16_f16acc.avg_power | W | 50.20 | - |  |
| tensor.fp16_f16acc.efficiency | TFLOPS/W | 2.51 | - |  |
| tensor.fp16_f16acc.avg_sm_clock | MHz | 2,561.00 | - |  |
| tensor.bf16 | TFLOPS | 125.92 | - |  |
| tensor.bf16.avg_power | W | 52.13 | - |  |
| tensor.bf16.efficiency | TFLOPS/W | 2.42 | - |  |
| tensor.bf16.avg_sm_clock | MHz | 2,561.00 | - |  |
| tensor.fp8 | TFLOPS | 249.04 | - |  |
| tensor.fp8.avg_power | W | 67.59 | - |  |
| tensor.fp8.efficiency | TFLOPS/W | 3.68 | - |  |
| tensor.fp8.avg_sm_clock | MHz | 2,528.00 | - |  |
| tensor.nvfp4 | TFLOPS | 492.51 | - |  |
| tensor.nvfp4.avg_power | W | 65.52 | - |  |
| tensor.nvfp4.efficiency | TFLOPS/W | 7.52 | - |  |
| tensor.nvfp4.avg_sm_clock | MHz | 2,501.47 | - |  |
| tensor.mxfp4 | TFLOPS | 492.94 | - |  |
| tensor.mxfp4.avg_power | W | 64.09 | - |  |
| tensor.mxfp4.efficiency | TFLOPS/W | 7.69 | - |  |
| tensor.mxfp4.avg_sm_clock | MHz | 2,506.98 | - |  |
| tensor.fp16_sparse | TFLOPS | 246.91 | - |  |
| tensor.fp16_sparse.avg_power | W | 64.16 | - |  |
| tensor.fp16_sparse.efficiency | TFLOPS/W | 3.85 | - |  |
| tensor.fp16_sparse.avg_sm_clock | MHz | 2,509.00 | - |  |
| tensor.fp8_sparse | TFLOPS | 489.72 | - |  |
| tensor.fp8_sparse.avg_power | W | 64.18 | - |  |
| tensor.fp8_sparse.efficiency | TFLOPS/W | 7.63 | - |  |
| tensor.fp8_sparse.avg_sm_clock | MHz | 2,489.00 | - |  |
| tensor.nvfp4_sparse | TFLOPS | 966.42 | - |  |
| tensor.nvfp4_sparse.avg_power | W | 63.85 | - |  |
| tensor.nvfp4_sparse.efficiency | TFLOPS/W | 15.14 | - |  |
| tensor.nvfp4_sparse.avg_sm_clock | MHz | 2,462.89 | - |  |
| cublaslt.fp32 | TFLOPS | 13.76 | 14.27 | +3.7% better |
| cublaslt.fp32.avg_power | W | 59.21 | 67.08 | +13.3% worse |
| cublaslt.fp32.efficiency | TFLOPS/W | 0.23 | 0.21 | -8.4% worse |
| cublaslt.fp32.avg_sm_clock | MHz | 2,005.10 | 2,090.02 | +4.2% better |
| cublaslt.tf32 | TFLOPS | 44.91 | 46.19 | +2.9% better |
| cublaslt.tf32.avg_power | W | 53.92 | 60.85 | +12.9% worse |
| cublaslt.tf32.efficiency | TFLOPS/W | 0.83 | 0.76 | -8.9% worse |
| cublaslt.tf32.avg_sm_clock | MHz | 1,997.49 | 2,067.40 | +3.5% better |
| cublaslt.fp16 | TFLOPS | 80.43 | 85.05 | +5.7% better |
| cublaslt.fp16.avg_power | W | 54.67 | 62.51 | +14.3% worse |
| cublaslt.fp16.efficiency | TFLOPS/W | 1.47 | 1.36 | -7.5% worse |
| cublaslt.fp16.avg_sm_clock | MHz | 1,906.73 | 2,002.00 | +5.0% better |
| cublaslt.bf16 | TFLOPS | 80.23 | 84.57 | +5.4% better |
| cublaslt.bf16.avg_power | W | 54.43 | 62.44 | +14.7% worse |
| cublaslt.bf16.efficiency | TFLOPS/W | 1.47 | 1.35 | -8.1% worse |
| cublaslt.bf16.avg_sm_clock | MHz | 1,937.96 | 2,017.84 | +4.1% better |
| cublaslt.fp8 | TFLOPS | 162.60 | 171.49 | +5.5% better |
| cublaslt.fp8.avg_power | W | 55.56 | 63.26 | +13.9% worse |
| cublaslt.fp8.efficiency | TFLOPS/W | 2.93 | 2.71 | -7.4% worse |
| cublaslt.fp8.avg_sm_clock | MHz | 1,917.12 | 1,990.74 | +3.8% better |
| cublaslt.nvfp4 | TFLOPS | 304.11 | 321.77 | +5.8% better |
| cublaslt.nvfp4.avg_power | W | 56.81 | 61.01 | +7.4% worse |
| cublaslt.nvfp4.efficiency | TFLOPS/W | 5.35 | 5.27 | -1.5% worse |
| cublaslt.nvfp4.avg_sm_clock | MHz | 1,901.71 | 1,948.69 | +2.5% better |
| tensorrt_rtx.fp16 | TFLOPS | 33.26 | 31.80 | -4.4% worse |
| tensorrt_rtx.fp16.avg_power | W | 45.01 | 42.72 | -5.1% better |
| tensorrt_rtx.fp16.efficiency | TFLOPS/W | 0.74 | 0.74 | +0.7% |
| tensorrt_rtx.fp16.avg_sm_clock | MHz | 2,420.57 | 2,420.39 | -0.0% |
| tensorrt_rtx.bf16 | TFLOPS | 32.11 | 32.78 | +2.1% better |
| tensorrt_rtx.bf16.avg_power | W | 43.59 | 44.29 | +1.6% worse |
| tensorrt_rtx.bf16.efficiency | TFLOPS/W | 0.74 | 0.74 | +0.5% |
| tensorrt_rtx.bf16.avg_sm_clock | MHz | 2,424.54 | 2,426.31 | +0.1% |
| tensorrt_rtx.fp8 | TFLOPS | 81.07 | 81.94 | +1.1% better |
| tensorrt_rtx.fp8.avg_power | W | 55.18 | 63.62 | +15.3% worse |
| tensorrt_rtx.fp8.efficiency | TFLOPS/W | 1.47 | 1.29 | -12.3% worse |
| tensorrt_rtx.fp8.avg_sm_clock | MHz | 1,963.58 | 2,097.39 | +6.8% better |
| tensorrt_rtx.nvfp4 | TFLOPS | 32.39 | 32.40 | +0.0% |
| tensorrt_rtx.nvfp4.avg_power | W | 40.84 | 40.56 | -0.7% |
| tensorrt_rtx.nvfp4.efficiency | TFLOPS/W | 0.79 | 0.80 | +0.7% |
| tensorrt_rtx.nvfp4.avg_sm_clock | MHz | 2,392.04 | 2,396.39 | +0.2% |
| tensorrt_rtx.fp16_sparse | TFLOPS | 32.51 | 33.26 | +2.3% better |
| tensorrt_rtx.fp16_sparse.avg_power | W | 38.79 | 40.31 | +3.9% worse |
| tensorrt_rtx.fp16_sparse.efficiency | TFLOPS/W | 0.84 | 0.83 | -1.5% worse |
| tensorrt_rtx.fp16_sparse.avg_sm_clock | MHz | 2,415.78 | 2,423.23 | +0.3% |
| tensorrt_rtx.fp8_sparse | TFLOPS | 85.10 | 87.00 | +2.2% better |
| tensorrt_rtx.fp8_sparse.avg_power | W | 55.61 | 63.05 | +13.4% worse |
| tensorrt_rtx.fp8_sparse.efficiency | TFLOPS/W | 1.53 | 1.38 | -9.8% worse |
| tensorrt_rtx.fp8_sparse.avg_sm_clock | MHz | 2,033.07 | 2,126.21 | +4.6% better |
| tensorrt.fp16 | TFLOPS | 81.96 | - |  |
| tensorrt.fp16.avg_power | W | 56.62 | - |  |
| tensorrt.fp16.efficiency | TFLOPS/W | 1.45 | - |  |
| tensorrt.fp16.avg_sm_clock | MHz | 1,903.52 | - |  |
| tensorrt.bf16 | TFLOPS | 87.42 | - |  |
| tensorrt.bf16.avg_power | W | 57.49 | - |  |
| tensorrt.bf16.efficiency | TFLOPS/W | 1.52 | - |  |
| tensorrt.bf16.avg_sm_clock | MHz | 1,948.60 | - |  |
| tensorrt.fp8 | TFLOPS | 148.08 | - |  |
| tensorrt.fp8.avg_power | W | 61.70 | - |  |
| tensorrt.fp8.efficiency | TFLOPS/W | 2.40 | - |  |
| tensorrt.fp8.avg_sm_clock | MHz | 1,946.44 | - |  |
| tensorrt.nvfp4 | TFLOPS | 70.10 | - |  |
| tensorrt.nvfp4.avg_power | W | 60.82 | - |  |
| tensorrt.nvfp4.efficiency | TFLOPS/W | 1.15 | - |  |
| tensorrt.nvfp4.avg_sm_clock | MHz | 2,081.80 | - |  |
| tensorrt.fp16_sparse | TFLOPS | 84.77 | - |  |
| tensorrt.fp16_sparse.avg_power | W | 57.33 | - |  |
| tensorrt.fp16_sparse.efficiency | TFLOPS/W | 1.48 | - |  |
| tensorrt.fp16_sparse.avg_sm_clock | MHz | 1,955.48 | - |  |
| tensorrt.fp8_sparse | TFLOPS | 195.27 | - |  |
| tensorrt.fp8_sparse.avg_power | W | 63.72 | - |  |
| tensorrt.fp8_sparse.efficiency | TFLOPS/W | 3.06 | - |  |
| tensorrt.fp8_sparse.avg_sm_clock | MHz | 2,122.40 | - |  |
| cutlass.nvfp4 | TFLOPS | 114.75 | - |  |
| cutlass.nvfp4.avg_power | W | 24.36 | - |  |
| cutlass.nvfp4.efficiency | TFLOPS/W | 4.71 | - |  |
| cutlass.nvfp4.avg_sm_clock | MHz | 2,363.18 | - |  |
| cutlass.mxfp4 | TFLOPS | 117.45 | - |  |
| cutlass.mxfp4.avg_power | W | 27.84 | - |  |
| cutlass.mxfp4.efficiency | TFLOPS/W | 4.22 | - |  |
| cutlass.mxfp4.avg_sm_clock | MHz | 2,368.30 | - |  |
| cutlass.mxfp8 | TFLOPS | 46.95 | - |  |
| cutlass.mxfp8.avg_power | W | 21.91 | - |  |
| cutlass.mxfp8.efficiency | TFLOPS/W | 2.14 | - |  |
| cutlass.mxfp8.avg_sm_clock | MHz | 2,348.45 | - |  |
| cutlass.fp8_blockwise | TFLOPS | 49.08 | - |  |
| cutlass.fp8_blockwise.avg_power | W | 23.26 | - |  |
| cutlass.fp8_blockwise.efficiency | TFLOPS/W | 2.11 | - |  |
| cutlass.fp8_blockwise.avg_sm_clock | MHz | 2,350.97 | - |  |
| cutlass.fp4_sparse | TFLOPS | 93.08 | - |  |
| cutlass.fp4_sparse.avg_power | W | 35.09 | - |  |
| cutlass.fp4_sparse.efficiency | TFLOPS/W | 2.65 | - |  |
| cutlass.fp4_sparse.avg_sm_clock | MHz | 2,392.33 | - |  |
| cutlass.fp8_sparse | TFLOPS | 58.64 | - |  |
| cutlass.fp8_sparse.avg_power | W | 23.65 | - |  |
| cutlass.fp8_sparse.efficiency | TFLOPS/W | 2.48 | - |  |
| cutlass.fp8_sparse.avg_sm_clock | MHz | 2,354.10 | - |  |
| disk.seq_write | MB/s | 281.28 | - |  |
| disk.seq_read | MB/s | 2,120.46 | - |  |
| disk.rand4k_write_qd1 | IOPS | 83.31 | - |  |
| disk.rand4k_write_qd1_latency | ms | 12.00 | - |  |
| disk.rand4k_read_qd1 | IOPS | 15,862.12 | - |  |
| disk.rand4k_read_qd1_latency | ms | 0.06 | - |  |
| disk.rand4k_read_qd8 | IOPS | 58,577.23 | - |  |

### Telemetry per phase

| phase | measure | bbaum-pc-7 linux 2026-12-28 baseline-performance-1 | bbaum-pc-7 linux 2026-12-28 baseline-balanced | change |
|---|---:|---:|---:|---:|
| idle | avg_gpu_power_w | 2.7 | 2.6 | -2.6% better |
| idle | peak_gpu_power_w | 2.9 | 2.7 | -4.2% better |
| idle | avg_gpu_sm_clock_mhz | 2,340.0 | 2,340.0 | +0.0% |
| idle | avg_gpu_clock_mhz | 2,340.0 | 2,340.0 | +0.0% |
| idle | peak_gpu_temp_c | 43.0 | 42.0 | -2.3% better |
| idle | peak_soc_temp_c | 45.7 | 44.7 | -2.2% better |
| idle | peak_thermal_c | 45.7 | 44.7 | -2.2% better |
| idle | avg_cpu_util_pct | 0.4 | 0.5 | +23.3% better |
| idle | avg_cpu_freq_mhz | 3,406.0 | 3,406.0 | +0.0% |
| idle | peak_ram_used_gb | 5.7 | 5.7 | -0.2% |
| idle | gpu_energy_wh | 0.0059 | 0.0057 | -3.4% better |
| cpu | avg_gpu_power_w | 4.0 | 3.9 | -2.5% better |
| cpu | peak_gpu_power_w | 4.7 | 4.8 | +1.7% worse |
| cpu | avg_gpu_sm_clock_mhz | 2,299.1 | 2,245.6 | -2.3% worse |
| cpu | avg_gpu_clock_mhz | 2,299.1 | 2,245.6 | -2.3% worse |
| cpu | peak_gpu_temp_c | 61.0 | 61.0 | +0.0% |
| cpu | peak_soc_temp_c | 98.3 | 98.4 | +0.1% |
| cpu | peak_thermal_c | 98.3 | 98.4 | +0.1% |
| cpu | avg_cpu_util_pct | 81.6 | 81.3 | -0.4% |
| cpu | avg_cpu_freq_mhz | 3,406.0 | 3,406.0 | +0.0% |
| cpu | peak_ram_used_gb | 8.6 | 8.6 | -0.3% |
| cpu | gpu_energy_wh | 0.1327 | 0.1292 | -2.6% better |
| cublaslt | avg_gpu_power_w | 55.4 | 61.6 | +11.2% worse |
| cublaslt | peak_gpu_power_w | 65.1 | 72.6 | +11.7% worse |
| cublaslt | avg_gpu_sm_clock_mhz | 1,979.2 | 2,059.1 | +4.0% better |
| cublaslt | avg_gpu_clock_mhz | 1,979.2 | 2,059.1 | +4.0% better |
| cublaslt | peak_gpu_temp_c | 76.0 | 78.0 | +2.6% worse |
| cublaslt | peak_soc_temp_c | 90.5 | 86.8 | -4.1% better |
| cublaslt | peak_thermal_c | 90.5 | 86.8 | -4.1% better |
| cublaslt | avg_cpu_util_pct | 5.3 | 5.8 | +9.0% better |
| cublaslt | avg_cpu_freq_mhz | 3,406.0 | 3,406.0 | +0.0% |
| cublaslt | peak_ram_used_gb | 7.2 | 7.3 | +2.0% worse |
| cublaslt | gpu_energy_wh | 2.6996 | 2.9845 | +10.6% worse |
| tensorrt_rtx | avg_gpu_power_w | 43.3 | 42.9 | -1.0% better |
| tensorrt_rtx | peak_gpu_power_w | 56.3 | 64.1 | +13.8% worse |
| tensorrt_rtx | avg_gpu_sm_clock_mhz | 2,342.5 | 2,364.1 | +0.9% |
| tensorrt_rtx | avg_gpu_clock_mhz | 2,342.5 | 2,364.1 | +0.9% |
| tensorrt_rtx | peak_gpu_temp_c | 72.0 | 75.0 | +4.2% worse |
| tensorrt_rtx | peak_soc_temp_c | 89.9 | 81.7 | -9.1% better |
| tensorrt_rtx | peak_thermal_c | 89.9 | 81.7 | -9.1% better |
| tensorrt_rtx | avg_cpu_util_pct | 5.5 | 6.3 | +13.2% better |
| tensorrt_rtx | avg_cpu_freq_mhz | 3,406.0 | 3,406.0 | +0.0% |
| tensorrt_rtx | peak_ram_used_gb | 7.2 | 7.2 | -0.7% |
| tensorrt_rtx | gpu_energy_wh | 2.3617 | 2.4447 | +3.5% worse |
| whole run | avg_gpu_power_w | 32.7 | 36.0 | +9.9% worse |
| whole run | peak_gpu_power_w | 73.6 | 72.6 | -1.3% better |
| whole run | avg_gpu_sm_clock_mhz | 2,308.1 | 2,241.8 | -2.9% worse |
| whole run | avg_gpu_clock_mhz | 2,308.1 | 2,241.8 | -2.9% worse |
| whole run | peak_gpu_temp_c | 76.0 | 78.0 | +2.6% worse |
| whole run | peak_soc_temp_c | 98.3 | 98.4 | +0.1% |
| whole run | peak_thermal_c | 98.3 | 98.4 | +0.1% |
| whole run | avg_cpu_util_pct | 10.2 | 21.4 | +110.9% better |
| whole run | avg_cpu_freq_mhz | 3,406.0 | 3,406.0 | +0.0% |
| whole run | peak_ram_used_gb | 9.9 | 8.6 | -13.4% better |
| whole run | gpu_energy_wh | 15.4435 | 5.6461 | -63.4% better |
