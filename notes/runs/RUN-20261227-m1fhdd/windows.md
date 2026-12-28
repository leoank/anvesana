# bbaum-pc-7 windows 2026-10-29 vs bbaum-pc-7 linux 2026-12-28 baseline-performance-2

- bbaum-pc-7_2026-12-28_191638_linux_baseline-performance-2 is partial

### System

|  | bbaum-pc-7 windows 2026-10-29 | bbaum-pc-7 linux 2026-12-28 baseline-performance-2 |
|---|---:|---:|
| run | bbaum-pc-7_2026-10-29_152707_windows | bbaum-pc-7_2026-12-28_191638_linux_baseline-performance-2 |
| started | 2026-10-29T15:27:07+00:00 | 2026-12-28T19:16:38+00:00 |
| hostname | bbaum-pc-7 | curiosity |
| platform | Windows-11-10.0.28000-SP0 | Linux-7.0.14-aarch64-with-glibc2.42 |
| bios | - | Insyde G2621NMS.111 (11/06/2026) |
| nvidia_driver | 621.01 | 615.78.08 |
| power_profile | mode=Best performance, plan=Balanced | governor=performance |
| on_ac_power | True | True |
| ram_gb | 32.75 | 128.9 |
| gpu_mem_total_gb | 103.08 | - |
| gpu_power_limit_w | None | None |
| gpu_max_sm_clock_mhz | 3003 | 3003 |
| python | 3.12.16 | 3.12.15 |
| gpu | NVIDIA RTX Spark N1X (6144-core Blackwell RTX GPU) | NVIDIA RTX Spark N1X (6144-core Blackwell RTX GPU) |

### Benchmarks

| metric | unit | bbaum-pc-7 windows 2026-10-29 | bbaum-pc-7 linux 2026-12-28 baseline-performance-2 | change |
|---|---:|---:|---:|---:|
| cpu.math_mops | MOps/s | 1,919.56 | 1,744.12 | -9.1% worse |
| cpu.math_mops_1core | MOps/s | 148.56 | 136.67 | -8.0% worse |
| cpu.fp64_gemm | GFLOPS | 426.54 | 412.80 | -3.2% worse |
| cpu.mem_copy_bandwidth | GB/s | 150.76 | 156.70 | +3.9% better |
| cpu.mem_copy_bandwidth_1core | GB/s | 45.66 | 47.98 | +5.1% better |
| gpu.mem_copy_bandwidth | GB/s | 251.57 | 251.48 | -0.0% |
| gpu.fp32_fma | TFLOPS | 29.49 | 29.58 | +0.3% |
| gpu.fp32_fma.avg_power | W | 68.60 | 69.57 | +1.4% worse |
| gpu.fp32_fma.efficiency | TFLOPS/W | 0.43 | 0.43 | -1.1% worse |
| gpu.fp32_fma.avg_sm_clock | MHz | 2,530.47 | 2,514.69 | -0.6% |
| gpu.fp16_mma_legacy | TFLOPS | 124.31 | 123.24 | -0.9% |
| gpu.fp16_mma_legacy.avg_power | W | 54.11 | 55.71 | +3.0% worse |
| gpu.fp16_mma_legacy.efficiency | TFLOPS/W | 2.30 | 2.21 | -3.7% worse |
| gpu.fp16_mma_legacy.avg_sm_clock | MHz | 2,561.00 | 2,535.00 | -1.0% worse |
| tensor.fp16 | TFLOPS | 125.44 | 125.80 | +0.3% |
| tensor.fp16.avg_power | W | 61.27 | 62.48 | +2.0% worse |
| tensor.fp16.efficiency | TFLOPS/W | 2.05 | 2.01 | -1.7% worse |
| tensor.fp16.avg_sm_clock | MHz | 2,561.00 | 2,554.67 | -0.2% |
| tensor.fp16_f16acc | TFLOPS | 125.49 | 125.90 | +0.3% |
| tensor.fp16_f16acc.avg_power | W | 48.76 | 50.43 | +3.4% worse |
| tensor.fp16_f16acc.efficiency | TFLOPS/W | 2.57 | 2.50 | -3.0% worse |
| tensor.fp16_f16acc.avg_sm_clock | MHz | 2,561.00 | 2,561.00 | +0.0% |
| tensor.bf16 | TFLOPS | 125.46 | 125.89 | +0.3% |
| tensor.bf16.avg_power | W | 50.84 | 52.44 | +3.1% worse |
| tensor.bf16.efficiency | TFLOPS/W | 2.47 | 2.40 | -2.7% worse |
| tensor.bf16.avg_sm_clock | MHz | 2,561.00 | 2,561.00 | +0.0% |
| tensor.fp8 | TFLOPS | 247.23 | 248.95 | +0.7% |
| tensor.fp8.avg_power | W | 65.56 | 67.93 | +3.6% worse |
| tensor.fp8.efficiency | TFLOPS/W | 3.77 | 3.66 | -2.8% worse |
| tensor.fp8.avg_sm_clock | MHz | 2,537.70 | 2,528.00 | -0.4% |
| tensor.nvfp4 | TFLOPS | 484.32 | 490.97 | +1.4% better |
| tensor.nvfp4.avg_power | W | 70.80 | 64.22 | -9.3% better |
| tensor.nvfp4.efficiency | TFLOPS/W | 6.84 | 7.64 | +11.8% better |
| tensor.nvfp4.avg_sm_clock | MHz | 2,527.03 | 2,495.78 | -1.2% worse |
| tensor.mxfp4 | TFLOPS | 496.07 | 491.81 | -0.9% |
| tensor.mxfp4.avg_power | W | 70.45 | 63.33 | -10.1% better |
| tensor.mxfp4.efficiency | TFLOPS/W | 7.04 | 7.77 | +10.3% better |
| tensor.mxfp4.avg_sm_clock | MHz | 2,533.60 | 2,502.00 | -1.2% worse |
| tensor.fp16_sparse | TFLOPS | 245.93 | 246.24 | +0.1% |
| tensor.fp16_sparse.avg_power | W | 68.44 | 63.22 | -7.6% better |
| tensor.fp16_sparse.efficiency | TFLOPS/W | 3.59 | 3.89 | +8.4% better |
| tensor.fp16_sparse.avg_sm_clock | MHz | 2,508.45 | 2,502.00 | -0.3% |
| tensor.fp8_sparse | TFLOPS | 490.31 | 488.12 | -0.4% |
| tensor.fp8_sparse.avg_power | W | 73.06 | 63.33 | -13.3% better |
| tensor.fp8_sparse.efficiency | TFLOPS/W | 6.71 | 7.71 | +14.8% better |
| tensor.fp8_sparse.avg_sm_clock | MHz | 2,502.42 | 2,482.05 | -0.8% |
| tensor.nvfp4_sparse | TFLOPS | 973.29 | 963.32 | -1.0% worse |
| tensor.nvfp4_sparse.avg_power | W | 76.04 | 63.24 | -16.8% better |
| tensor.nvfp4_sparse.efficiency | TFLOPS/W | 12.80 | 15.23 | +19.0% better |
| tensor.nvfp4_sparse.avg_sm_clock | MHz | 2,488.11 | 2,454.05 | -1.4% worse |
| cublaslt.fp32 | TFLOPS | 14.63 | 13.67 | -6.5% worse |
| cublaslt.fp32.avg_power | W | 66.91 | 58.93 | -11.9% better |
| cublaslt.fp32.efficiency | TFLOPS/W | 0.22 | 0.23 | +6.1% better |
| cublaslt.fp32.avg_sm_clock | MHz | 2,064.41 | 2,002.99 | -3.0% worse |
| cublaslt.tf32 | TFLOPS | 47.29 | 46.10 | -2.5% worse |
| cublaslt.tf32.avg_power | W | 60.14 | 54.21 | -9.9% better |
| cublaslt.tf32.efficiency | TFLOPS/W | 0.79 | 0.85 | +8.1% better |
| cublaslt.tf32.avg_sm_clock | MHz | 2,082.11 | 2,005.85 | -3.7% worse |
| cublaslt.fp16 | TFLOPS | 85.63 | 79.90 | -6.7% worse |
| cublaslt.fp16.avg_power | W | 61.01 | 53.21 | -12.8% better |
| cublaslt.fp16.efficiency | TFLOPS/W | 1.40 | 1.50 | +7.0% better |
| cublaslt.fp16.avg_sm_clock | MHz | 1,973.05 | 1,870.92 | -5.2% worse |
| cublaslt.bf16 | TFLOPS | 86.34 | 83.28 | -3.5% worse |
| cublaslt.bf16.avg_power | W | 61.29 | 54.12 | -11.7% better |
| cublaslt.bf16.efficiency | TFLOPS/W | 1.41 | 1.54 | +9.2% better |
| cublaslt.bf16.avg_sm_clock | MHz | 1,995.77 | 1,874.22 | -6.1% worse |
| cublaslt.fp8 | TFLOPS | 170.20 | 162.41 | -4.6% worse |
| cublaslt.fp8.avg_power | W | 63.62 | 55.49 | -12.8% better |
| cublaslt.fp8.efficiency | TFLOPS/W | 2.68 | 2.93 | +9.4% better |
| cublaslt.fp8.avg_sm_clock | MHz | 2,005.37 | 1,898.61 | -5.3% worse |
| cublaslt.nvfp4 | TFLOPS | 330.70 | 301.92 | -8.7% worse |
| cublaslt.nvfp4.avg_power | W | 61.49 | 51.72 | -15.9% better |
| cublaslt.nvfp4.efficiency | TFLOPS/W | 5.38 | 5.84 | +8.6% better |
| cublaslt.nvfp4.avg_sm_clock | MHz | 1,961.91 | 1,786.55 | -8.9% worse |
| tensorrt_rtx.fp16 | TFLOPS | 28.34 | 32.81 | +15.8% better |
| tensorrt_rtx.fp16.avg_power | W | 39.32 | 43.69 | +11.1% worse |
| tensorrt_rtx.fp16.efficiency | TFLOPS/W | 0.72 | 0.75 | +4.2% better |
| tensorrt_rtx.fp16.avg_sm_clock | MHz | 2,067.43 | 2,413.48 | +16.7% better |
| tensorrt_rtx.bf16 | TFLOPS | 28.21 | 31.67 | +12.3% better |
| tensorrt_rtx.bf16.avg_power | W | 38.70 | 43.35 | +12.0% worse |
| tensorrt_rtx.bf16.efficiency | TFLOPS/W | 0.73 | 0.73 | +0.2% |
| tensorrt_rtx.bf16.avg_sm_clock | MHz | 2,058.27 | 2,424.09 | +17.8% better |
| tensorrt_rtx.fp8 | TFLOPS | 63.63 | 82.10 | +29.0% better |
| tensorrt_rtx.fp8.avg_power | W | 60.02 | 54.61 | -9.0% better |
| tensorrt_rtx.fp8.efficiency | TFLOPS/W | 1.06 | 1.50 | +41.8% better |
| tensorrt_rtx.fp8.avg_sm_clock | MHz | 2,270.34 | 1,925.65 | -15.2% worse |
| tensorrt_rtx.nvfp4 | TFLOPS | 25.99 | 32.32 | +24.4% better |
| tensorrt_rtx.nvfp4.avg_power | W | 35.79 | 41.70 | +16.5% worse |
| tensorrt_rtx.nvfp4.efficiency | TFLOPS/W | 0.73 | 0.78 | +6.7% better |
| tensorrt_rtx.nvfp4.avg_sm_clock | MHz | 2,016.80 | 2,389.90 | +18.5% better |
| tensorrt_rtx.fp16_sparse | TFLOPS | 27.97 | 32.12 | +14.8% better |
| tensorrt_rtx.fp16_sparse.avg_power | W | 35.35 | 39.06 | +10.5% worse |
| tensorrt_rtx.fp16_sparse.efficiency | TFLOPS/W | 0.79 | 0.82 | +3.9% better |
| tensorrt_rtx.fp16_sparse.avg_sm_clock | MHz | 2,043.98 | 2,415.78 | +18.2% better |
| tensorrt_rtx.fp8_sparse | TFLOPS | 63.07 | 81.50 | +29.2% better |
| tensorrt_rtx.fp8_sparse.avg_power | W | 53.38 | 54.90 | +2.9% worse |
| tensorrt_rtx.fp8_sparse.efficiency | TFLOPS/W | 1.18 | 1.48 | +25.6% better |
| tensorrt_rtx.fp8_sparse.avg_sm_clock | MHz | 2,259.56 | 2,029.92 | -10.2% worse |
| disk.seq_write | MB/s | 2,777.03 | 280.01 | -89.9% worse |
| disk.seq_read | MB/s | 4,058.18 | 2,135.58 | -47.4% worse |
| disk.rand4k_write_qd1 | IOPS | 35,947.17 | 83.72 | -99.8% worse |
| disk.rand4k_write_qd1_latency | ms | 0.03 | 11.94 | +42836.0% worse |
| disk.rand4k_read_qd1 | IOPS | 12,029.98 | 13,361.37 | +11.1% better |
| disk.rand4k_read_qd1_latency | ms | 0.08 | 0.07 | -10.0% better |
| disk.rand4k_read_qd8 | IOPS | 125,899.27 | 58,492.45 | -53.5% worse |
| tensorrt.fp16 | TFLOPS | - | 82.94 |  |
| tensorrt.fp16.avg_power | W | - | 59.24 |  |
| tensorrt.fp16.efficiency | TFLOPS/W | - | 1.40 |  |
| tensorrt.fp16.avg_sm_clock | MHz | - | 1,924.83 |  |
| tensorrt.bf16 | TFLOPS | - | 81.49 |  |
| tensorrt.bf16.avg_power | W | - | 49.42 |  |
| tensorrt.bf16.efficiency | TFLOPS/W | - | 1.65 |  |
| tensorrt.bf16.avg_sm_clock | MHz | - | 1,804.50 |  |
| tensorrt.fp8 | TFLOPS | - | 139.25 |  |
| tensorrt.fp8.avg_power | W | - | 55.97 |  |
| tensorrt.fp8.efficiency | TFLOPS/W | - | 2.49 |  |
| tensorrt.fp8.avg_sm_clock | MHz | - | 1,832.83 |  |
| tensorrt.nvfp4 | TFLOPS | - | 68.41 |  |
| tensorrt.nvfp4.avg_power | W | - | 58.73 |  |
| tensorrt.nvfp4.efficiency | TFLOPS/W | - | 1.16 |  |
| tensorrt.nvfp4.avg_sm_clock | MHz | - | 2,053.58 |  |
| tensorrt.fp16_sparse | TFLOPS | - | 89.12 |  |
| tensorrt.fp16_sparse.avg_power | W | - | 54.61 |  |
| tensorrt.fp16_sparse.efficiency | TFLOPS/W | - | 1.63 |  |
| tensorrt.fp16_sparse.avg_sm_clock | MHz | - | 1,979.32 |  |
| tensorrt.fp8_sparse | TFLOPS | - | 189.82 |  |
| tensorrt.fp8_sparse.avg_power | W | - | 60.01 |  |
| tensorrt.fp8_sparse.efficiency | TFLOPS/W | - | 3.16 |  |
| tensorrt.fp8_sparse.avg_sm_clock | MHz | - | 2,083.56 |  |
| cutlass.nvfp4 | TFLOPS | - | 106.82 |  |
| cutlass.nvfp4.avg_power | W | - | 24.60 |  |
| cutlass.nvfp4.efficiency | TFLOPS/W | - | 4.34 |  |
| cutlass.nvfp4.avg_sm_clock | MHz | - | 2,362.15 |  |
| cutlass.mxfp4 | TFLOPS | - | 115.66 |  |
| cutlass.mxfp4.avg_power | W | - | 28.35 |  |
| cutlass.mxfp4.efficiency | TFLOPS/W | - | 4.08 |  |
| cutlass.mxfp4.avg_sm_clock | MHz | - | 2,368.50 |  |
| cutlass.mxfp8 | TFLOPS | - | 45.99 |  |
| cutlass.mxfp8.avg_power | W | - | 22.23 |  |
| cutlass.mxfp8.efficiency | TFLOPS/W | - | 2.07 |  |
| cutlass.mxfp8.avg_sm_clock | MHz | - | 2,348.54 |  |
| cutlass.fp8_blockwise | TFLOPS | - | 49.83 |  |
| cutlass.fp8_blockwise.avg_power | W | - | 23.87 |  |
| cutlass.fp8_blockwise.efficiency | TFLOPS/W | - | 2.09 |  |
| cutlass.fp8_blockwise.avg_sm_clock | MHz | - | 2,350.58 |  |
| cutlass.fp4_sparse | TFLOPS | - | 92.81 |  |
| cutlass.fp4_sparse.avg_power | W | - | 35.51 |  |
| cutlass.fp4_sparse.efficiency | TFLOPS/W | - | 2.61 |  |
| cutlass.fp4_sparse.avg_sm_clock | MHz | - | 2,396.18 |  |
| cutlass.fp8_sparse | TFLOPS | - | 60.73 |  |
| cutlass.fp8_sparse.avg_power | W | - | 23.84 |  |
| cutlass.fp8_sparse.efficiency | TFLOPS/W | - | 2.55 |  |
| cutlass.fp8_sparse.avg_sm_clock | MHz | - | 2,351.39 |  |

### Telemetry per phase

| phase | measure | bbaum-pc-7 windows 2026-10-29 | bbaum-pc-7 linux 2026-12-28 baseline-performance-2 | change |
|---|---:|---:|---:|---:|
| idle | avg_gpu_power_w | 1.5 | 2.6 | +74.2% worse |
| idle | peak_gpu_power_w | 2.9 | 2.8 | -3.5% better |
| idle | avg_gpu_sm_clock_mhz | 1,536.5 | 2,340.0 | +52.3% better |
| idle | avg_gpu_clock_mhz | 1,536.5 | 2,340.0 | +52.3% better |
| idle | peak_gpu_temp_c | 43.0 | 42.0 | -2.3% better |
| idle | peak_soc_temp_c | 63.7 | 44.7 | -29.8% better |
| idle | peak_thermal_c | 63.7 | 44.7 | -29.8% better |
| idle | avg_cpu_util_pct | 6.0 | 0.3 | -94.5% worse |
| idle | avg_cpu_freq_mhz | 2,199.0 | 3,406.0 | +54.9% better |
| idle | peak_ram_used_gb | 8.7 | 5.7 | -35.2% better |
| idle | gpu_energy_wh | 0.0038 | 0.0058 | +52.6% worse |
| cpu | avg_gpu_power_w | 0.7 | 4.0 | +503.0% worse |
| cpu | peak_gpu_power_w | 4.7 | 4.8 | +1.5% worse |
| cpu | avg_gpu_sm_clock_mhz | 1,115.8 | 2,297.1 | +105.9% better |
| cpu | avg_gpu_clock_mhz | 1,115.8 | 2,297.1 | +105.9% better |
| cpu | peak_gpu_temp_c | 58.0 | 62.0 | +6.9% worse |
| cpu | peak_soc_temp_c | 98.4 | 98.5 | +0.1% |
| cpu | peak_thermal_c | 98.4 | 98.5 | +0.1% |
| cpu | avg_cpu_util_pct | 78.4 | 80.0 | +2.0% better |
| cpu | avg_cpu_freq_mhz | 3,144.8 | 3,406.0 | +8.3% better |
| cpu | peak_ram_used_gb | 11.8 | 8.6 | -27.2% better |
| cpu | gpu_energy_wh | 0.0223 | 0.1339 | +500.4% worse |
| gpu | avg_gpu_power_w | 59.8 | 61.1 | +2.2% worse |
| gpu | peak_gpu_power_w | 70.8 | 73.8 | +4.3% worse |
| gpu | avg_gpu_sm_clock_mhz | 2,547.8 | 2,528.1 | -0.8% |
| gpu | avg_gpu_clock_mhz | 2,547.8 | 2,528.1 | -0.8% |
| gpu | peak_gpu_temp_c | 72.0 | 75.0 | +4.2% worse |
| gpu | peak_soc_temp_c | 83.9 | 87.9 | +4.8% worse |
| gpu | peak_thermal_c | 83.9 | 87.9 | +4.8% worse |
| gpu | avg_cpu_util_pct | 4.0 | 5.3 | +32.4% better |
| gpu | avg_cpu_freq_mhz | 1,660.3 | 3,406.0 | +105.1% better |
| gpu | peak_ram_used_gb | 8.9 | 6.0 | -33.2% better |
| gpu | gpu_energy_wh | 1.3348 | 1.3805 | +3.4% worse |
| tensor | avg_gpu_power_w | 64.3 | 60.6 | -5.8% better |
| tensor | peak_gpu_power_w | 76.3 | 71.5 | -6.3% better |
| tensor | avg_gpu_sm_clock_mhz | 2,520.3 | 2,514.3 | -0.2% |
| tensor | avg_gpu_clock_mhz | 2,520.3 | 2,514.3 | -0.2% |
| tensor | peak_gpu_temp_c | 78.0 | 77.0 | -1.3% better |
| tensor | peak_soc_temp_c | 94.8 | 88.7 | -6.4% better |
| tensor | peak_thermal_c | 94.8 | 88.7 | -6.4% better |
| tensor | avg_cpu_util_pct | 4.5 | 5.3 | +18.6% better |
| tensor | avg_cpu_freq_mhz | 1,477.0 | 3,406.0 | +130.6% better |
| tensor | peak_ram_used_gb | 8.9 | 6.0 | -32.8% better |
| tensor | gpu_energy_wh | 1.8661 | 1.7587 | -5.8% better |
| cublaslt | avg_gpu_power_w | 61.3 | 54.7 | -10.8% better |
| cublaslt | peak_gpu_power_w | 71.1 | 65.6 | -7.8% better |
| cublaslt | avg_gpu_sm_clock_mhz | 2,005.5 | 1,953.7 | -2.6% worse |
| cublaslt | avg_gpu_clock_mhz | 2,005.5 | 1,953.7 | -2.6% worse |
| cublaslt | peak_gpu_temp_c | 76.0 | 80.0 | +5.3% worse |
| cublaslt | peak_soc_temp_c | 85.8 | 89.0 | +3.7% worse |
| cublaslt | peak_thermal_c | 85.8 | 89.0 | +3.7% worse |
| cublaslt | avg_cpu_util_pct | 6.0 | 5.3 | -11.7% worse |
| cublaslt | avg_cpu_freq_mhz | 1,660.8 | 3,406.0 | +105.1% better |
| cublaslt | peak_ram_used_gb | 9.6 | 7.3 | -24.2% better |
| cublaslt | gpu_energy_wh | 2.7357 | 2.6680 | -2.5% better |
| tensorrt_rtx | avg_gpu_power_w | 39.6 | 43.1 | +8.9% worse |
| tensorrt_rtx | peak_gpu_power_w | 61.0 | 55.9 | -8.3% better |
| tensorrt_rtx | avg_gpu_sm_clock_mhz | 2,061.7 | 2,336.9 | +13.4% better |
| tensorrt_rtx | avg_gpu_clock_mhz | 2,061.7 | 2,336.9 | +13.4% better |
| tensorrt_rtx | peak_gpu_temp_c | 74.0 | 77.0 | +4.1% worse |
| tensorrt_rtx | peak_soc_temp_c | 87.5 | 91.6 | +4.7% worse |
| tensorrt_rtx | peak_thermal_c | 87.5 | 91.6 | +4.7% worse |
| tensorrt_rtx | avg_cpu_util_pct | 9.7 | 5.5 | -43.1% worse |
| tensorrt_rtx | avg_cpu_freq_mhz | 2,159.3 | 3,406.0 | +57.7% better |
| tensorrt_rtx | peak_ram_used_gb | 9.5 | 7.1 | -25.6% better |
| tensorrt_rtx | gpu_energy_wh | 2.4131 | 2.3630 | -2.1% better |
| disk | avg_gpu_power_w | 0.3 | 3.0 | +896.7% worse |
| disk | peak_gpu_power_w | 0.4 | 3.7 | +919.4% worse |
| disk | avg_gpu_sm_clock_mhz | 1,255.1 | 2,340.2 | +86.5% better |
| disk | avg_gpu_clock_mhz | 1,255.1 | 2,340.2 | +86.5% better |
| disk | peak_gpu_temp_c | 52.0 | 49.0 | -5.8% better |
| disk | peak_soc_temp_c | 76.5 | 57.4 | -25.0% better |
| disk | peak_thermal_c | 76.5 | 57.4 | -25.0% better |
| disk | avg_cpu_util_pct | 12.7 | 1.7 | -86.4% worse |
| disk | avg_cpu_freq_mhz | 2,421.9 | 3,406.0 | +40.6% better |
| disk | peak_ram_used_gb | 8.5 | 5.7 | -32.9% better |
| disk | gpu_energy_wh | 0.0005 | 0.0597 | +11840.0% worse |
| whole run | avg_gpu_power_w | 38.6 | 32.7 | -15.4% better |
| whole run | peak_gpu_power_w | 76.3 | 73.8 | -3.3% better |
| whole run | avg_gpu_sm_clock_mhz | 1,874.5 | 2,300.3 | +22.7% better |
| whole run | avg_gpu_clock_mhz | 1,874.5 | 2,300.3 | +22.7% better |
| whole run | peak_gpu_temp_c | 78.0 | 80.0 | +2.6% worse |
| whole run | peak_soc_temp_c | 98.4 | 98.5 | +0.1% |
| whole run | peak_thermal_c | 98.4 | 98.5 | +0.1% |
| whole run | avg_cpu_util_pct | 17.4 | 10.1 | -42.1% worse |
| whole run | avg_cpu_freq_mhz | 2,004.2 | 3,406.0 | +69.9% better |
| whole run | peak_ram_used_gb | 11.8 | 10.5 | -10.5% better |
| whole run | gpu_energy_wh | 8.4697 | 15.4131 | +82.0% worse |
