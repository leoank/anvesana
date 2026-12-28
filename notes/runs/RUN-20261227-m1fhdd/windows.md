# bbaum-pc-7 windows 2026-10-29 vs bbaum-pc-7 linux 2026-12-28 baseline-performance-3


### System

|  | bbaum-pc-7 windows 2026-10-29 | bbaum-pc-7 linux 2026-12-28 baseline-performance-3 |
|---|---:|---:|
| run | bbaum-pc-7_2026-10-29_152707_windows | bbaum-pc-7_2026-12-28_200902_linux_baseline-performance-3 |
| started | 2026-10-29T15:27:07+00:00 | 2026-12-28T20:09:02+00:00 |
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

| metric | unit | bbaum-pc-7 windows 2026-10-29 | bbaum-pc-7 linux 2026-12-28 baseline-performance-3 | change |
|---|---:|---:|---:|---:|
| cpu.math_mops | MOps/s | 1,919.56 | 1,723.90 | -10.2% worse |
| cpu.math_mops_1core | MOps/s | 148.56 | 137.44 | -7.5% worse |
| cpu.fp64_gemm | GFLOPS | 426.54 | 409.56 | -4.0% worse |
| cpu.mem_copy_bandwidth | GB/s | 150.76 | 156.54 | +3.8% better |
| cpu.mem_copy_bandwidth_1core | GB/s | 45.66 | 47.82 | +4.7% better |
| gpu.mem_copy_bandwidth | GB/s | 251.57 | 251.52 | -0.0% |
| gpu.fp32_fma | TFLOPS | 29.49 | 29.60 | +0.4% |
| gpu.fp32_fma.avg_power | W | 68.60 | 68.97 | +0.5% |
| gpu.fp32_fma.efficiency | TFLOPS/W | 0.43 | 0.43 | -0.2% |
| gpu.fp32_fma.avg_sm_clock | MHz | 2,530.47 | 2,523.52 | -0.3% |
| gpu.fp16_mma_legacy | TFLOPS | 124.31 | 122.76 | -1.2% worse |
| gpu.fp16_mma_legacy.avg_power | W | 54.11 | 55.46 | +2.5% worse |
| gpu.fp16_mma_legacy.efficiency | TFLOPS/W | 2.30 | 2.21 | -3.7% worse |
| gpu.fp16_mma_legacy.avg_sm_clock | MHz | 2,561.00 | 2,535.00 | -1.0% worse |
| tensor.fp16 | TFLOPS | 125.44 | 125.82 | +0.3% |
| tensor.fp16.avg_power | W | 61.27 | 62.51 | +2.0% worse |
| tensor.fp16.efficiency | TFLOPS/W | 2.05 | 2.01 | -1.7% worse |
| tensor.fp16.avg_sm_clock | MHz | 2,561.00 | 2,555.95 | -0.2% |
| tensor.fp16_f16acc | TFLOPS | 125.49 | 125.88 | +0.3% |
| tensor.fp16_f16acc.avg_power | W | 48.76 | 50.51 | +3.6% worse |
| tensor.fp16_f16acc.efficiency | TFLOPS/W | 2.57 | 2.49 | -3.2% worse |
| tensor.fp16_f16acc.avg_sm_clock | MHz | 2,561.00 | 2,561.00 | +0.0% |
| tensor.bf16 | TFLOPS | 125.46 | 125.86 | +0.3% |
| tensor.bf16.avg_power | W | 50.84 | 52.54 | +3.4% worse |
| tensor.bf16.efficiency | TFLOPS/W | 2.47 | 2.40 | -2.9% worse |
| tensor.bf16.avg_sm_clock | MHz | 2,561.00 | 2,561.00 | +0.0% |
| tensor.fp8 | TFLOPS | 247.23 | 248.94 | +0.7% |
| tensor.fp8.avg_power | W | 65.56 | 68.06 | +3.8% worse |
| tensor.fp8.efficiency | TFLOPS/W | 3.77 | 3.66 | -3.0% worse |
| tensor.fp8.avg_sm_clock | MHz | 2,537.70 | 2,528.00 | -0.4% |
| tensor.nvfp4 | TFLOPS | 484.32 | 491.03 | +1.4% better |
| tensor.nvfp4.avg_power | W | 70.80 | 64.14 | -9.4% better |
| tensor.nvfp4.efficiency | TFLOPS/W | 6.84 | 7.66 | +11.9% better |
| tensor.nvfp4.avg_sm_clock | MHz | 2,527.03 | 2,496.56 | -1.2% worse |
| tensor.mxfp4 | TFLOPS | 496.07 | 492.17 | -0.8% |
| tensor.mxfp4.avg_power | W | 70.45 | 63.62 | -9.7% better |
| tensor.mxfp4.efficiency | TFLOPS/W | 7.04 | 7.74 | +9.9% better |
| tensor.mxfp4.avg_sm_clock | MHz | 2,533.60 | 2,502.00 | -1.2% worse |
| tensor.fp16_sparse | TFLOPS | 245.93 | 246.39 | +0.2% |
| tensor.fp16_sparse.avg_power | W | 68.44 | 63.68 | -7.0% better |
| tensor.fp16_sparse.efficiency | TFLOPS/W | 3.59 | 3.87 | +7.7% better |
| tensor.fp16_sparse.avg_sm_clock | MHz | 2,508.45 | 2,507.67 | -0.0% |
| tensor.fp8_sparse | TFLOPS | 490.31 | 488.29 | -0.4% |
| tensor.fp8_sparse.avg_power | W | 73.06 | 63.53 | -13.0% better |
| tensor.fp8_sparse.efficiency | TFLOPS/W | 6.71 | 7.69 | +14.5% better |
| tensor.fp8_sparse.avg_sm_clock | MHz | 2,502.42 | 2,483.00 | -0.8% |
| tensor.nvfp4_sparse | TFLOPS | 973.29 | 963.57 | -1.0% |
| tensor.nvfp4_sparse.avg_power | W | 76.04 | 63.46 | -16.5% better |
| tensor.nvfp4_sparse.efficiency | TFLOPS/W | 12.80 | 15.18 | +18.6% better |
| tensor.nvfp4_sparse.avg_sm_clock | MHz | 2,488.11 | 2,456.67 | -1.3% worse |
| cublaslt.fp32 | TFLOPS | 14.63 | 13.66 | -6.6% worse |
| cublaslt.fp32.avg_power | W | 66.91 | 58.79 | -12.1% better |
| cublaslt.fp32.efficiency | TFLOPS/W | 0.22 | 0.23 | +6.3% better |
| cublaslt.fp32.avg_sm_clock | MHz | 2,064.41 | 2,002.01 | -3.0% worse |
| cublaslt.tf32 | TFLOPS | 47.29 | 45.47 | -3.9% worse |
| cublaslt.tf32.avg_power | W | 60.14 | 52.72 | -12.3% better |
| cublaslt.tf32.efficiency | TFLOPS/W | 0.79 | 0.86 | +9.7% better |
| cublaslt.tf32.avg_sm_clock | MHz | 2,082.11 | 1,999.97 | -3.9% worse |
| cublaslt.fp16 | TFLOPS | 85.63 | 80.92 | -5.5% worse |
| cublaslt.fp16.avg_power | W | 61.01 | 53.52 | -12.3% better |
| cublaslt.fp16.efficiency | TFLOPS/W | 1.40 | 1.51 | +7.7% better |
| cublaslt.fp16.avg_sm_clock | MHz | 1,973.05 | 1,889.96 | -4.2% worse |
| cublaslt.bf16 | TFLOPS | 86.34 | 83.25 | -3.6% worse |
| cublaslt.bf16.avg_power | W | 61.29 | 53.04 | -13.5% better |
| cublaslt.bf16.efficiency | TFLOPS/W | 1.41 | 1.57 | +11.4% better |
| cublaslt.bf16.avg_sm_clock | MHz | 1,995.77 | 1,878.97 | -5.9% worse |
| cublaslt.fp8 | TFLOPS | 170.20 | 165.00 | -3.1% worse |
| cublaslt.fp8.avg_power | W | 63.62 | 54.82 | -13.8% better |
| cublaslt.fp8.efficiency | TFLOPS/W | 2.68 | 3.01 | +12.5% better |
| cublaslt.fp8.avg_sm_clock | MHz | 2,005.37 | 1,901.66 | -5.2% worse |
| cublaslt.nvfp4 | TFLOPS | 330.70 | 305.29 | -7.7% worse |
| cublaslt.nvfp4.avg_power | W | 61.49 | 50.30 | -18.2% better |
| cublaslt.nvfp4.efficiency | TFLOPS/W | 5.38 | 6.07 | +12.9% better |
| cublaslt.nvfp4.avg_sm_clock | MHz | 1,961.91 | 1,792.02 | -8.7% worse |
| tensorrt_rtx.fp16 | TFLOPS | 28.34 | 32.83 | +15.8% better |
| tensorrt_rtx.fp16.avg_power | W | 39.32 | 43.70 | +11.2% worse |
| tensorrt_rtx.fp16.efficiency | TFLOPS/W | 0.72 | 0.75 | +4.2% better |
| tensorrt_rtx.fp16.avg_sm_clock | MHz | 2,067.43 | 2,416.49 | +16.9% better |
| tensorrt_rtx.bf16 | TFLOPS | 28.21 | 33.09 | +17.3% better |
| tensorrt_rtx.bf16.avg_power | W | 38.70 | 45.10 | +16.5% worse |
| tensorrt_rtx.bf16.efficiency | TFLOPS/W | 0.73 | 0.73 | +0.7% |
| tensorrt_rtx.bf16.avg_sm_clock | MHz | 2,058.27 | 2,428.42 | +18.0% better |
| tensorrt_rtx.fp8 | TFLOPS | 63.63 | 83.04 | +30.5% better |
| tensorrt_rtx.fp8.avg_power | W | 60.02 | 53.99 | -10.0% better |
| tensorrt_rtx.fp8.efficiency | TFLOPS/W | 1.06 | 1.54 | +45.1% better |
| tensorrt_rtx.fp8.avg_sm_clock | MHz | 2,270.34 | 1,904.88 | -16.1% worse |
| tensorrt_rtx.nvfp4 | TFLOPS | 25.99 | 32.52 | +25.1% better |
| tensorrt_rtx.nvfp4.avg_power | W | 35.79 | 40.88 | +14.2% worse |
| tensorrt_rtx.nvfp4.efficiency | TFLOPS/W | 0.73 | 0.80 | +9.5% better |
| tensorrt_rtx.nvfp4.avg_sm_clock | MHz | 2,016.80 | 2,391.30 | +18.6% better |
| tensorrt_rtx.fp16_sparse | TFLOPS | 27.97 | 33.31 | +19.1% better |
| tensorrt_rtx.fp16_sparse.avg_power | W | 35.35 | 39.49 | +11.7% worse |
| tensorrt_rtx.fp16_sparse.efficiency | TFLOPS/W | 0.79 | 0.84 | +6.6% better |
| tensorrt_rtx.fp16_sparse.avg_sm_clock | MHz | 2,043.98 | 2,413.98 | +18.1% better |
| tensorrt_rtx.fp8_sparse | TFLOPS | 63.07 | 81.67 | +29.5% better |
| tensorrt_rtx.fp8_sparse.avg_power | W | 53.38 | 55.29 | +3.6% worse |
| tensorrt_rtx.fp8_sparse.efficiency | TFLOPS/W | 1.18 | 1.48 | +25.0% better |
| tensorrt_rtx.fp8_sparse.avg_sm_clock | MHz | 2,259.56 | 2,050.20 | -9.3% worse |
| disk.seq_write | MB/s | 2,777.03 | 283.82 | -89.8% worse |
| disk.seq_read | MB/s | 4,058.18 | 2,155.45 | -46.9% worse |
| disk.rand4k_write_qd1 | IOPS | 35,947.17 | 85.42 | -99.8% worse |
| disk.rand4k_write_qd1_latency | ms | 0.03 | 11.71 | +41984.7% worse |
| disk.rand4k_read_qd1 | IOPS | 12,029.98 | 12,735.15 | +5.9% better |
| disk.rand4k_read_qd1_latency | ms | 0.08 | 0.08 | -5.5% better |
| disk.rand4k_read_qd8 | IOPS | 125,899.27 | 60,615.43 | -51.9% worse |
| tensorrt.fp16 | TFLOPS | - | 87.00 |  |
| tensorrt.fp16.avg_power | W | - | 56.13 |  |
| tensorrt.fp16.efficiency | TFLOPS/W | - | 1.55 |  |
| tensorrt.fp16.avg_sm_clock | MHz | - | 1,922.13 |  |
| tensorrt.bf16 | TFLOPS | - | 85.96 |  |
| tensorrt.bf16.avg_power | W | - | 55.10 |  |
| tensorrt.bf16.efficiency | TFLOPS/W | - | 1.56 |  |
| tensorrt.bf16.avg_sm_clock | MHz | - | 1,915.57 |  |
| tensorrt.fp8 | TFLOPS | - | 142.69 |  |
| tensorrt.fp8.avg_power | W | - | 57.38 |  |
| tensorrt.fp8.efficiency | TFLOPS/W | - | 2.49 |  |
| tensorrt.fp8.avg_sm_clock | MHz | - | 1,870.38 |  |
| tensorrt.nvfp4 | TFLOPS | - | 68.25 |  |
| tensorrt.nvfp4.avg_power | W | - | 57.99 |  |
| tensorrt.nvfp4.efficiency | TFLOPS/W | - | 1.18 |  |
| tensorrt.nvfp4.avg_sm_clock | MHz | - | 2,030.41 |  |
| tensorrt.fp16_sparse | TFLOPS | - | 81.93 |  |
| tensorrt.fp16_sparse.avg_power | W | - | 53.60 |  |
| tensorrt.fp16_sparse.efficiency | TFLOPS/W | - | 1.53 |  |
| tensorrt.fp16_sparse.avg_sm_clock | MHz | - | 1,923.09 |  |
| tensorrt.fp8_sparse | TFLOPS | - | 191.87 |  |
| tensorrt.fp8_sparse.avg_power | W | - | 59.19 |  |
| tensorrt.fp8_sparse.efficiency | TFLOPS/W | - | 3.24 |  |
| tensorrt.fp8_sparse.avg_sm_clock | MHz | - | 2,077.70 |  |
| cutlass.nvfp4 | TFLOPS | - | 104.05 |  |
| cutlass.nvfp4.avg_power | W | - | 24.35 |  |
| cutlass.nvfp4.efficiency | TFLOPS/W | - | 4.27 |  |
| cutlass.nvfp4.avg_sm_clock | MHz | - | 2,361.61 |  |
| cutlass.mxfp4 | TFLOPS | - | 114.88 |  |
| cutlass.mxfp4.avg_power | W | - | 28.28 |  |
| cutlass.mxfp4.efficiency | TFLOPS/W | - | 4.06 |  |
| cutlass.mxfp4.avg_sm_clock | MHz | - | 2,369.48 |  |
| cutlass.mxfp8 | TFLOPS | - | 46.95 |  |
| cutlass.mxfp8.avg_power | W | - | 22.14 |  |
| cutlass.mxfp8.efficiency | TFLOPS/W | - | 2.12 |  |
| cutlass.mxfp8.avg_sm_clock | MHz | - | 2,347.98 |  |
| cutlass.fp8_blockwise | TFLOPS | - | 49.88 |  |
| cutlass.fp8_blockwise.avg_power | W | - | 23.62 |  |
| cutlass.fp8_blockwise.efficiency | TFLOPS/W | - | 2.11 |  |
| cutlass.fp8_blockwise.avg_sm_clock | MHz | - | 2,351.67 |  |
| cutlass.fp4_sparse | TFLOPS | - | 91.73 |  |
| cutlass.fp4_sparse.avg_power | W | - | 33.53 |  |
| cutlass.fp4_sparse.efficiency | TFLOPS/W | - | 2.74 |  |
| cutlass.fp4_sparse.avg_sm_clock | MHz | - | 2,377.74 |  |
| cutlass.fp8_sparse | TFLOPS | - | 59.79 |  |
| cutlass.fp8_sparse.avg_power | W | - | 23.88 |  |
| cutlass.fp8_sparse.efficiency | TFLOPS/W | - | 2.50 |  |
| cutlass.fp8_sparse.avg_sm_clock | MHz | - | 2,352.09 |  |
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

### Telemetry per phase

| phase | measure | bbaum-pc-7 windows 2026-10-29 | bbaum-pc-7 linux 2026-12-28 baseline-performance-3 | change |
|---|---:|---:|---:|---:|
| idle | avg_gpu_power_w | 1.5 | 2.6 | +75.5% worse |
| idle | peak_gpu_power_w | 2.9 | 2.8 | -2.8% better |
| idle | avg_gpu_sm_clock_mhz | 1,536.5 | 2,340.0 | +52.3% better |
| idle | avg_gpu_clock_mhz | 1,536.5 | 2,340.0 | +52.3% better |
| idle | peak_gpu_temp_c | 43.0 | 44.0 | +2.3% worse |
| idle | peak_soc_temp_c | 63.7 | 46.7 | -26.7% better |
| idle | peak_thermal_c | 63.7 | 46.7 | -26.7% better |
| idle | avg_cpu_util_pct | 6.0 | 0.3 | -95.2% worse |
| idle | avg_cpu_freq_mhz | 2,199.0 | 3,406.0 | +54.9% better |
| idle | peak_ram_used_gb | 8.7 | 5.7 | -35.2% better |
| idle | gpu_energy_wh | 0.0038 | 0.0059 | +55.3% worse |
| cpu | avg_gpu_power_w | 0.7 | 4.0 | +504.5% worse |
| cpu | peak_gpu_power_w | 4.7 | 4.8 | +1.3% worse |
| cpu | avg_gpu_sm_clock_mhz | 1,115.8 | 2,301.7 | +106.3% better |
| cpu | avg_gpu_clock_mhz | 1,115.8 | 2,301.7 | +106.3% better |
| cpu | peak_gpu_temp_c | 58.0 | 61.0 | +5.2% worse |
| cpu | peak_soc_temp_c | 98.4 | 98.4 | +0.0% |
| cpu | peak_thermal_c | 98.4 | 98.4 | +0.0% |
| cpu | avg_cpu_util_pct | 78.4 | 81.6 | +4.1% better |
| cpu | avg_cpu_freq_mhz | 3,144.8 | 3,406.0 | +8.3% better |
| cpu | peak_ram_used_gb | 11.8 | 8.7 | -26.5% better |
| cpu | gpu_energy_wh | 0.0223 | 0.1342 | +501.8% worse |
| gpu | avg_gpu_power_w | 59.8 | 60.0 | +0.4% |
| gpu | peak_gpu_power_w | 70.8 | 74.5 | +5.2% worse |
| gpu | avg_gpu_sm_clock_mhz | 2,547.8 | 2,529.5 | -0.7% |
| gpu | avg_gpu_clock_mhz | 2,547.8 | 2,529.5 | -0.7% |
| gpu | peak_gpu_temp_c | 72.0 | 74.0 | +2.8% worse |
| gpu | peak_soc_temp_c | 83.9 | 86.3 | +2.9% worse |
| gpu | peak_thermal_c | 83.9 | 86.3 | +2.9% worse |
| gpu | avg_cpu_util_pct | 4.0 | 5.3 | +31.7% better |
| gpu | avg_cpu_freq_mhz | 1,660.3 | 3,406.0 | +105.1% better |
| gpu | peak_ram_used_gb | 8.9 | 6.0 | -32.2% better |
| gpu | gpu_energy_wh | 1.3348 | 1.3756 | +3.1% worse |
| tensor | avg_gpu_power_w | 64.3 | 61.1 | -5.1% better |
| tensor | peak_gpu_power_w | 76.3 | 72.2 | -5.4% better |
| tensor | avg_gpu_sm_clock_mhz | 2,520.3 | 2,517.7 | -0.1% |
| tensor | avg_gpu_clock_mhz | 2,520.3 | 2,517.7 | -0.1% |
| tensor | peak_gpu_temp_c | 78.0 | 76.0 | -2.6% better |
| tensor | peak_soc_temp_c | 94.8 | 88.0 | -7.2% better |
| tensor | peak_thermal_c | 94.8 | 88.0 | -7.2% better |
| tensor | avg_cpu_util_pct | 4.5 | 5.3 | +18.8% better |
| tensor | avg_cpu_freq_mhz | 1,477.0 | 3,406.0 | +130.6% better |
| tensor | peak_ram_used_gb | 8.9 | 6.0 | -31.8% better |
| tensor | gpu_energy_wh | 1.8661 | 1.7681 | -5.3% better |
| cublaslt | avg_gpu_power_w | 61.3 | 54.2 | -11.6% better |
| cublaslt | peak_gpu_power_w | 71.1 | 65.6 | -7.7% better |
| cublaslt | avg_gpu_sm_clock_mhz | 2,005.5 | 1,957.5 | -2.4% worse |
| cublaslt | avg_gpu_clock_mhz | 2,005.5 | 1,957.5 | -2.4% worse |
| cublaslt | peak_gpu_temp_c | 76.0 | 76.0 | +0.0% |
| cublaslt | peak_soc_temp_c | 85.8 | 91.1 | +6.2% worse |
| cublaslt | peak_thermal_c | 85.8 | 91.1 | +6.2% worse |
| cublaslt | avg_cpu_util_pct | 6.0 | 5.3 | -10.9% worse |
| cublaslt | avg_cpu_freq_mhz | 1,660.8 | 3,406.0 | +105.1% better |
| cublaslt | peak_ram_used_gb | 9.6 | 7.3 | -24.3% better |
| cublaslt | gpu_energy_wh | 2.7357 | 2.6441 | -3.3% better |
| tensorrt_rtx | avg_gpu_power_w | 39.6 | 43.5 | +9.9% worse |
| tensorrt_rtx | peak_gpu_power_w | 61.0 | 56.5 | -7.3% better |
| tensorrt_rtx | avg_gpu_sm_clock_mhz | 2,061.7 | 2,338.8 | +13.4% better |
| tensorrt_rtx | avg_gpu_clock_mhz | 2,061.7 | 2,338.8 | +13.4% better |
| tensorrt_rtx | peak_gpu_temp_c | 74.0 | 73.0 | -1.4% better |
| tensorrt_rtx | peak_soc_temp_c | 87.5 | 89.3 | +2.1% worse |
| tensorrt_rtx | peak_thermal_c | 87.5 | 89.3 | +2.1% worse |
| tensorrt_rtx | avg_cpu_util_pct | 9.7 | 5.5 | -42.9% worse |
| tensorrt_rtx | avg_cpu_freq_mhz | 2,159.3 | 3,406.0 | +57.7% better |
| tensorrt_rtx | peak_ram_used_gb | 9.5 | 7.3 | -22.8% better |
| tensorrt_rtx | gpu_energy_wh | 2.4131 | 2.3487 | -2.7% better |
| disk | avg_gpu_power_w | 0.3 | 3.2 | +956.7% worse |
| disk | peak_gpu_power_w | 0.4 | 3.8 | +950.0% worse |
| disk | avg_gpu_sm_clock_mhz | 1,255.1 | 2,340.5 | +86.5% better |
| disk | avg_gpu_clock_mhz | 1,255.1 | 2,340.5 | +86.5% better |
| disk | peak_gpu_temp_c | 52.0 | 53.0 | +1.9% worse |
| disk | peak_soc_temp_c | 76.5 | 61.7 | -19.3% better |
| disk | peak_thermal_c | 76.5 | 61.7 | -19.3% better |
| disk | avg_cpu_util_pct | 12.7 | 1.8 | -85.9% worse |
| disk | avg_cpu_freq_mhz | 2,421.9 | 3,406.0 | +40.6% better |
| disk | peak_ram_used_gb | 8.5 | 5.7 | -32.3% better |
| disk | gpu_energy_wh | 0.0005 | 0.0633 | +12560.0% worse |
| whole run | avg_gpu_power_w | 38.6 | 31.9 | -17.3% better |
| whole run | peak_gpu_power_w | 76.3 | 74.5 | -2.4% better |
| whole run | avg_gpu_sm_clock_mhz | 1,874.5 | 2,305.7 | +23.0% better |
| whole run | avg_gpu_clock_mhz | 1,874.5 | 2,305.7 | +23.0% better |
| whole run | peak_gpu_temp_c | 78.0 | 76.0 | -2.6% better |
| whole run | peak_soc_temp_c | 98.4 | 98.4 | +0.0% |
| whole run | peak_thermal_c | 98.4 | 98.4 | +0.0% |
| whole run | avg_cpu_util_pct | 17.4 | 10.7 | -38.9% worse |
| whole run | avg_cpu_freq_mhz | 2,004.2 | 3,406.0 | +69.9% better |
| whole run | peak_ram_used_gb | 11.8 | 66.6 | +465.0% worse |
| whole run | gpu_energy_wh | 8.4697 | 15.6821 | +85.2% worse |
