---
id: EXP-20261127-jtq8tp
type: experiment
schema_version: 1
title: Which sensors can an unprivileged monitoring daemon read on curiosity (Linux) and rogue (macOS), from which interfaces, at what cost per sample?
project: PRJ-0001
status: concluded          # planned | active | paused | concluded | abandoned
outcome: positive           # null | positive | negative | inconclusive | infra
influenced_by: []
created: 2026-11-27
author: agent:claude-anvesana-cpu-microarchitecture
protocols: []
materials: []
tags: [phase-9, monitoring, sensors]
review: pending
---

## Question
`anvesana monitor` (ADR-0022) must sample, without root, what `hw/monitor.py` logs: CPU
utilisation, clock and temperature, SoC and hottest thermal zone, memory, GPU utilisation,
memory, temperature, power and clocks, clock-throttle reasons, and AC state. Which of these
can a Rust daemon read on curiosity (NixOS, N1X, NVIDIA driver) and on rogue (macOS, M3 Max),
from which interface, and how long does one sample of each take?

## Hypothesis and predictions
H1, curiosity: everything without root.
- Thermal zones and hwmon in sysfs (SoC and per-sensor temperatures).
- Per-CPU `scaling_cur_freq`; `/proc/stat` and `/proc/meminfo`.
- `power_supply` for AC state and battery power.
- NVML through `libnvidia-ml.so.1` from `/run/opengl-driver/lib`: the same GPU fields as pynvml.
- A full sample under 5 ms.

H1, rogue: utilisation, memory and AC state from Mach and IOKit power-source calls;
temperatures from the SMC (IOKit, unprivileged); CPU and GPU power and P-state residency from
IOReport, as macmon does without sudo.

If false: a sensor needing root is left out, or read through a helper that the NixOS and
nix-darwin modules run with the capability it needs.

## Plan
1. curiosity: a shell inventory of sysfs, `/proc`, NVML and `nvidia-smi`, as an ordinary user;
   the cost of reading each file.
2. rogue: a shell inventory (`sysctl`, `pmset`, `ioreg` power sources and SMC presence).
3. A Rust probe in `anvesana-sys` per interface that needs code (NVML by dlopen; SMC and
   IOReport on macOS), with the time per sample.

## Success criteria
For each column of `telemetry.csv`, per node: the interface, whether it needs root, and the
time per sample, so the samplers can be written.

## Runs
One line per run after its link, what was tried and what it showed; `yajna validate`
rejects a bare link here. Metric runs also land in results.tsv.
- [[RUN-20261127-jtz7v9]] curiosity: ACPI thermal zones (two bogus), hwmon (NVMe, Wi-Fi, fan, battery, USB-C), per-CPU cpufreq and power_supply all readable without root; no CPU/SoC power source; NVML fails until reboot after today's driver switch
- [[RUN-20261127-jtz9z0]] rogue: memory, load, AC and battery readable without root; SMC and PMU temperature/power sensors present but need a code probe; powermetrics needs root
- [[RUN-20261127-jxeh9n]] The Rust samplers without root: curiosity 67 metrics in about 30 ms (ACPI-backed hwmon and battery reads 13-17 ms each), NVML down until reboot; rogue 22 metrics in 0.3 ms, still without temperatures and power
- (no run) rogue temperatures from the HID event system: 44 sensors without root, about 37 ms a sample, sensor order stable across three processes (checked by hand while writing the sampler, e3220cb); to be recorded with the IOReport run
- [[RUN-20261202-rg5knd]] curiosity installed, driver matching: NVML up without root in 0.3 ms; GPU utilisation, temperature, power, clocks and event bits, but no memory figures or memory clock (not supported on the N1X's unified memory)
- [[RUN-20261202-rjxknh]] rogue: IOReport without root (612 channels, 5-10 ms): energy per rail in each channel's own unit, cluster performance-state residency that maps one to one onto pmgr's frequency tables; GPU states do not match their table; HID sensor names stable in 3 processes
- [[RUN-20261202-rr3pxd]] rogue, the IOReport sampler against references: P clusters report their top state (4.05 GHz) while a P core measures 3.61, so the cluster figure is nominal, not effective; power not judged (four cores busy throughout), needs powermetrics side by side
- [[RUN-20261202-s9q8yw]] rogue, IOReport power against powermetrics paired by second: CPU within 2-6 % (sampler slightly low), GPU within tens of mW; the load only reached about 15 W

## Conclusion
Draft, for the author to approve. Positive, with two limits. An unprivileged daemon reads every
`telemetry.csv` column on both nodes.
- **curiosity:** sysfs, /proc and NVML by dlopen (RUN-20261127-jtz7v9, RUN-20261127-jxeh9n,
  RUN-20261202-rg5knd).
  - Cost: about 31 ms a sample, nearly all of it ACPI-backed hwmon and battery reads.
  - No CPU or SoC power source.
  - NVML has no memory figures or memory clock on the unified-memory N1X.
  - Two ACPI zones are not temperatures and are left out by name (EXP-20261202-rff1ca).
- **rogue:** Mach, IOKit power sources, the HID event system for 45 temperature sensors, and
  IOReport for power by rail, CPU cluster clocks and GPU residency (RUN-20261202-rjxknh).
  - No root needed; powermetrics is not needed either.
  - IOReport power matches powermetrics within 2-6 % on CPU and tens of mW on GPU
    (RUN-20261202-s9q8yw).

H1's predictions were wrong in two places:
- curiosity's full sample takes 31 ms, not under 5 ms.
- rogue's temperatures come from HID, not the SMC.

Limits:
- **CPU clock on rogue:** the cluster clock is the performance state, not the effective clock
  (a P core measured 3.61 GHz in the 4.05 GHz state, RUN-20261202-rr3pxd).
- **GPU clock on rogue:** not mapped, since its states do not match the pmgr table and no GPU
  load was run.
- **Load tested:** power agreement was checked only up to about 15 W.
