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
- [ ] [[PHS-20261222-ffbyee]] Phase 10 Daily-driver hardening on curiosity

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
Listed from each experiment's `asks:` and `found:` (ADR-0056).
