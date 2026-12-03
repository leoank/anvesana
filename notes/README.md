---
id: PRJ-0001
type: project
schema_version: 1
title: "anvesana: node health benchmarks"
status: active            # active | paused | concluded | moved | archived
code: .               # code/<name> here, or a repository URL once it moves out
created: 2026-10-31
author: ank
tags: [benchmarks, fleet-health, nvidia-n1x, linux-bring-up, windows-on-arm]
---

## Introduction
anvesana runs the same GPU / CPU / memory / disk benchmark suite on every machine in the
fleet on a schedule (monthly), keeps every run, and flags nodes that are getting slower,
hotter or broken against a committed baseline. Off-the-shelf suites measure one thing
once. The fleet needs the same methodology, versioned, on Windows and Linux, ARM and x86,
with power and clocks recorded next to throughput, because the NVIDIA RTX Spark N1X is
power-capped and its numbers move with firmware.

Its second job is platform bring-up. The first N1X machine (`bbaum-pc-7`, an MSI Prestige
N16 Flip AI+) ships with Windows on ARM, and Linux support for the SoC is young.
`bench inventory` records what the hardware is and which driver runs each part, so Linux
can be ported against a reference and its progress measured as a gap list. The design is
`docs/architecture.md`; the machine's findings, including what worked and what failed, are
in `docs/n1x-bringup-log.md`.

## Progress
- [x] [[PHS-20261118-eazcrp]] Phase 0 Node health
- [x] [[PHS-20261118-eazdsa]] Phase 1 Windows reference inventory
- [x] [[PHS-20261118-eazdtx]] Phase 2 Vendor controls mapped
- [x] [[PHS-20261118-eazdv0]] Phase 3 Linux inventory on hardware
- [ ] [[PHS-20261118-eazdx1]] Phase 4 Close the gap list
- [ ] [[PHS-20261118-eazdzb]] Phase 5 Benchmarks on Linux
- [ ] [[PHS-20261118-eazdzr]] Phase 6 Platform controls on Linux
- [ ] [[PHS-20261118-eazdd9]] RTX Spark replication
- [ ] [[PHS-20261126-j578z8]] Phase 7 Rust workspace and library API
- [ ] [[PHS-20261126-j578f8]] Phase 8 CPU microarchitecture characterisation
- [x] [[PHS-20261126-j578qm]] Phase 9 Continuous monitoring for the Grafana stack

## Open questions
- Does the Linux collector work on real sysfs? It has only been tested on a synthetic tree. (2026-11-07: yes, `bench inventory collect` ran on bbaum-pc-7's live NixOS, phase 3.)
- Is writing the EC through `MSI_ACPI.Set_AP` safe with the `Get_AP` layout, and which bytes hold the battery charge limit?
- What does the `5B3CC38A-…` WMI event (notify 0xC0) carry: hotkeys, tablet mode, AC?
- Where does Linux get tablet mode? MSI Center sets `ConvertibleSlateMode` itself; the sensor hub's hinge angle is the likely source.
- Is the Nano Pen MPP 2.x or USI?
- Which component does each ESRT "Device Firmware" GUID update?
- Does Fn + F8 (keyboard backlight) work on Linux through the EC alone?
- Where does the RGB controller report brightness (`02 b1` returned only its echo)?
- Does Linux answer `_OSI("Windows 2022")` true, hiding SVP0, SSPM, HFRP, NH1X and NMAP? Is SSPM (NVDA8400) the non-Windows counterpart of NVPCF? (2026-11-07: yes, it hides them; SSPM is the SCMI endpoint for the SoC's USB/I2C/PCIe power, not a GPU power table.)
- BitLocker on C: is TPM+PIN with an existing recovery password (preflight 2026-11-05): a Secure Boot change would trigger recovery, so the key must be stored off the machine and BitLocker suspended first (ADR-0016). Is it already in the Microsoft account?
- Is the GPU memory reservation (96 GB) a firmware carve-out that Linux cannot reclaim? CUDA on Windows sees 110.5 GiB; the ProArt saw 116 GiB on Linux. (2026-11-07: on this MSI, yes: Linux sees 30.4 GB at 96 GB reserved, 120 GiB at 4 GB.)

- Why does rogue's M3 Max P-core sustain 3.61 GHz under a single-threaded add chain on AC in high-power mode, when 10 ms slices reach 4.04 GHz?
- Does the X925 really keep 960 NOPs in flight (Chips and Cheese: about 525 in practice, 768 quoted)? Is NOP filler counted the same as real instructions?

## Design
- One process per benchmark and a methodology `VERSION` per benchmark; health refuses to compare across versions.
- Inventory snapshots are separate from runs and stored next to them (ADR-0001).
- Inventory collection needs no admin on Windows (ADR-0002); anything needing admin or able to change hardware state is a separate, read-only or flash-safe script (ADR-0008, 0009).
- Devices are joined across OSes on ACPI path, then on a normalized `match_id` (ADR-0003).
- Records carry no keys, serials or user names in JSON (ADR-0004).

## Lessons
- Windows' USB ETW providers (USBXHCI, UCX, USBHUB3) do not log HID control-transfer payloads, even with `FullDataBusTrace`. The RGB protocol came from MSI's .NET code instead (ADR-0009).
- `GetSystemFirmwareTable('ACPI', 'SSDT')` returns only the first SSDT; the rest are under `HKLM\HARDWARE\ACPI`.
- A size cap alone does not separate firmware from GPU user-mode data (`nvoptix.bin` is 63 MiB); an exclusion list is needed (ADR-0005).
- MSI Center's UI strings list every MSI laptop's modes; this model offers only five (no Cooler Boost, Super Battery or fan options). Ask the person at the machine before trusting a UI string.
- `NvWmiBrightness` is registered by NVIDIA's Windows driver, not the ACPI tables, so Linux's `nvidia-wmi-ec-backlight` does not apply.
- RGB commands are accepted while the backlight is off but show nothing; check Fn + F8 before concluding a lighting test failed.
- A substring privacy filter leaked `OS_Product_Key`; match exact names (ADR-0004).
- yajna 0.18.1's Windows build wrote CRLF pages that its validator rejected; 0.19.0 (native ARM64) writes LF, so the manual conversion is gone and only `.gitattributes` remains (ADR-0011, superseded by ADR-0012).
- Without SSPM (NVDA8400) the NV-Kernels USB and I2C controllers do not probe: they are powered over SCMI through `power_wrap`, and SSPM is hidden from `_OSI("Windows 2022")`. A Linux image for this machine needs `acpi_osi="!Windows 2022"` or the SSPM DSDT override.
- Ventoy injects its own initramfs ahead of the ISO's, so an initrd ACPI override never reaches the kernel; boot override images from a stick written directly.
- ISO copies out of WSL through `/mnt/c` came out corrupted twice (same size, a few bytes changed); copy through `\\wsl.localhost` and check sha256 after every copy.
- A random pointer chase that repeats the same addresses every lap is learnt by the correlation prefetcher of Cortex-X925 and A725: L3 and SLC read 60-90 % low. Use a pattern that changes address and order every lap ([[EXP-20261126-j579v6]], ADR-0023).
- macOS QoS classes do not pin: a background thread ran on P-cores. Label every macOS measurement by a clock measured in the same slice ([[EXP-20261126-j5790q]]).
- On the live image, mount data drives with `x-systemd.automount`: N1X USB enumerates after power_wrap/SSPM, later than a 10 s device timeout.

## Experiments
One line per experiment after its link, what it asks and what came of it; `yajna validate`
rejects a bare link here. Newest last.
- [[EXP-20261104-ssfn9a]] Is NVPCF's power data really opaque, and which ACPI devices does the firmware hide from Linux? Five such devices found in the tables (SVP0, SSPM, HFRP, NH1X, NMAP); all hidden from Linux by default, confirmed on hardware. NPCF tables not disassembled yet.
- [[EXP-20261104-ssfqvw]] Windows baseline: GPT-OSS decode speed and GPU clock on AC and battery, with NVPCF on and off. 120B 63.5 tok/s on AC; disabling NPCF changes nothing.
- [[EXP-20261104-ssfs86]] Does WSL2 match native Windows for llama.cpp and for vLLM with 8 concurrent clients? Yes (within 3 % for 120B); vLLM 302 tok/s with 8 clients.
- [[EXP-20261104-ssfv1c]] Native NixOS with stock ACPI: is the GPU clock locked on AC only, and how much memory does Linux get? Stock ACPI does not boot; with SSPM exposed Linux decodes 7–12 % faster than Windows at 2.5 GHz, and gets only the non-reserved RAM.
- [[EXP-20261104-ssfy1p]] Does exposing the hidden SSPM (NVDA8400) device give Linux working GPU power management? SSPM is what powers USB/I2C on Linux; with it alone Linux runs at full speed.
- [[EXP-20261110-q6a1yn]] What does the host have to send SCP0 (NVDA8200) for the MSFW1111 sensor hub to start answering on SPI?
- [[EXP-20261110-rwymta]] Why does the sensor hub never interrupt on Linux: is the reset response's edge lost before spi-hid enables its IRQ?
- [[EXP-20261113-0c42xp]] Why does the sensor hub's accelerometer hang in runtime resume, and why does iio-sensor-proxy get no first sample? The hub reports a powered-off sensor's interval as 0xffffffff and the kernel sleeps ~49.7 days on the -EINVAL (patch 0004); on a desk it sends nothing at hysteresis 0.02 (udev: 0); GET_INPUT_REPORT is never answered. Concluded positive: the three fixes give an orientation at boot
- [[EXP-20261117-sm6c0e]] Where can Linux get the hinge angle and tablet mode on curiosity: the sensor hub's custom sensors or its two accelerometers? Not the custom sensors; the lid and base accelerometers give the hinge angle within ~5°
- [[EXP-20261118-ejmvrd]] Does native Linux (curiosity, NixOS) match Windows on the compute suite: CPU, GPU, tensor cores, cuBLASLt and TensorRT for RTX?
- [[EXP-20261121-h11gbm]] Can an EQ measured against Windows bring curiosity's speakers on Linux to MSI's tuning?
- [[EXP-20261126-j579d9]] Which timer and clock-normalisation give cycle-accurate CPU microbenchmarks without perf counters on curiosity (N1X) and rogue (M3 Max)? The generic counter, and the add-chain clock (exactly one add per cycle by the root PMU count) measured around each repeat (ADR-0026) (draft)
- [[EXP-20261126-j5790q]] Can macOS QoS classes place a benchmark thread on M3 Max P-cores or E-cores? No: a background thread ran on P-cores; results are labelled by measured clock, E-cores on macOS are degraded (draft)
- [[EXP-20261126-j579v6]] Does a Rust pointer chase reproduce the cache plateaus, and do huge pages remove TLB cost? Yes with a long chain pattern: a correlation prefetcher learns the simple chain on X925/A725; L1-L3 within 0-11 % of Chips and Cheese (draft)
- [[EXP-20261126-j57a97]] Build-time or run-time generated code for structure tests? Both work on Linux and macOS; run-time chosen for flexibility; A725 window edge at the published 224 (draft)
- [[EXP-20261126-j57awm]] What are the latency and bandwidth curves of curiosity's X925 and A725 cores in each cluster, and does the 8 MB vs 16 MB L3 asymmetry show? Yes: latency to L3 within 0-11 % of GB10, L3 steps at 8 and 16 MiB, DRAM read asymmetric (cluster 1144 up to 107 GB/s, cluster 56 about 55), latency under load 117 to 212 ns (draft)
- [[EXP-20261126-j57bkq]] How long does a cache line take between cores on curiosity, within a cluster and across its two clusters? 23-41 ns within, 84-101 ns across: GB10's block structure, at about half its published latencies; neither the definition nor the waiting loop explains the gap (draft, negative)
- [[EXP-20261126-j57bhy]] Do our out-of-order structure tests reproduce Chips and Cheese's published Cortex-X925 and A725 sizes on curiosity? Yes for the A725's ROB, both cores' FP schedulers, L1 and L2 TLBs, store forwarding and BTB levels; open: the X925's NOP count (954) and integer schedulers (+14 %), and the return stack, which the test cannot see on these cores (draft)
- [[EXP-20261127-j6k89f]] What instruction fetch bandwidth and instruction latencies and throughputs do curiosity's X925 and A725 cores have? X925 10 per cycle to 64 KiB, A725 5; integer and FP rates as published (draft)
- [[EXP-20261126-j57bak]] What do the M3 Max P-cores and E-cores look like on the same suite, and which tests does macOS prevent? A full P-core record and a partial E-core one (only a `taskpolicy -c background` process reaches the E-cores, and its clock wanders); core-to-core and huge pages impossible on macOS (draft)
- [[EXP-20261127-jtq8tp]] Which sensors can an unprivileged monitoring daemon read on curiosity (Linux) and rogue (macOS), from which interfaces, at what cost per sample?
- [[EXP-20261202-rff1ca]] Does anvesana monitor --csv write the same telemetry.csv as hw/monitor.py, sampled side by side on curiosity and rogue?
- [[EXP-20261203-hmds0e]] Can nvidia-drm scale the N1X panel so GNOME offers a mirror mode with an external monitor? (planned: modetest on eDP-1 first, then a scaling patch)
- [[EXP-20261203-hq07fn]] Can a ScreenCast-portal viewer mirror the panel onto an external monitor under GNOME? Yes as a stopgap: no dialog after the first start, DMA-BUF straight to the sink, ~56 fps; CPU 143 % of a core measured during an unrelated build; ships as n1x-mirror (draft)
- [[EXP-20261203-qedsce]] Where does curiosity's power go in s2idle, and does the NVIDIA driver's S0ix mode cut it?
