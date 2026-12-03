---
id: EXP-20261203-qedsce
type: experiment
schema_version: 1
title: Where does curiosity's power go in s2idle, and does the NVIDIA driver's S0ix mode cut it?
project: PRJ-0001
status: active            # planned | active | paused | concluded | abandoned
outcome: null             # null | positive | negative | inconclusive | infra
influenced_by: []
created: 2026-12-03
author: agent:claude
protocols: []
materials: []
tags: [suspend, power]
review: pending
---

## Question

Suspend on curiosity (s2idle, NVIDIA 615.78.08, kernel 7.0.14-1022-nvidia) enters and resumes
cleanly (12 successes, 0 failures in `/sys/power/suspend_stats` on 2026-12-03), but after 3 h
in a bag the machine came out hot and upower's history shows the battery falling 72 % -> 29 %
in 2 h 36 min asleep (~16 W of a 97 Wh pack), against ~11 W awake and idle with the screen
on (87 -> 84 % in 16 min). How much does it draw asleep, measured, and which part of the SoC
keeps drawing it? Does the NVIDIA driver's `NVreg_EnableS0ixPowerManagement=1` (0 today)
bring it down?

What is known going in: the CPUs have only `LPI-0` (WFI) and `LPI-1` (core off) in ACPI, no
cluster or system state, so in s2idle the cores park but nothing deeper is asked of the SoC;
the GPU (PCI 000f:01:00.0) sits in D0, runtime status active, while awake; `n1x-lps0` makes
the LPS0 `_DSM` 3/7/5 calls before the s2idle loop; firmware `deep` (PSCI system suspend)
is offered but never resumed on 2026-11-09 (why `mem_sleep_default=s2idle`). Windows uses
Modern Standby with NVIDIA's PEP (`NVDA6210`), which Linux has no counterpart for. The two
short wakes on 2026-12-03 (18:21, 18:38) were ACPI events on IRQ 70 (lid, power button),
each re-suspended by the closed lid: not a wake storm.

## Hypothesis and predictions

- H1: s2idle draws about what awake idle does (>= 8 W). If true, a timed 15-min suspend on
  battery uses >= 2 Wh; if false (< 2 W, a working standby), the bag heat came from
  something else (a wake that did not re-suspend).
- H2: the GPU is the main part of it: with `nvidia.NVreg_EnableS0ixPowerManagement=1` on
  the kernel command line the same suspend draws at least 30 % less. If not, the driver's
  S0ix path does nothing on GB20B and the remaining suspects are the SoC's uncore and memory,
  which only a firmware sleep state (`deep`, or a PEP-like constraint) can reach.

## Plan

1. Baseline ([[RUN-20261203-qethzp]]): today's config, one 15-min suspend on battery woken
   by the ACPI time-and-alarm device's DC timer (`ACPI000E`, caps 0xF7: wakes on DC), the
   battery's charge counter read before and for two minutes after; also temperatures, fan,
   the GPU's PCI power state, s2idle entries per idle state and the wakeup IRQ. Answers H1
   and whether the timer can wake the machine (the next runs need it).
2. S0ix arm: one boot with `nvidia.NVreg_EnableS0ixPowerManagement=1` added at the
   systemd-boot menu (`e`), same script. Answers H2. No config change until it shows a gain.
3. Depending on 1-2: try `deep` once more on 615.78.08 (it was tried only on the first
   install, under another driver) with a recovery plan, or read what the PEP asks of the
   SoC on Windows.

## Success criteria

A sleep power in watts for each arm from the charge counter (not from upower's percentage),
with the timer wake confirmed, and a decision on which arm to keep or what to try next.
Done when either suspend draws under ~2 W or the remaining draw has a named cause.

## Runs
One line per run after its link, what was tried and what it showed; `yajna validate`
rejects a bare link here. Metric runs also land in results.tsv.
- [[RUN-20261203-qethzp]] baseline, 615.78.08 with S0ix off: 15.8 W in a 17.5-min s2idle against 12.2 W awake; H1 holds; the DC timer woke it 149 s late (or something else did)
- [[RUN-20261203-r4y7tj]] S0ix arm: the baseline on a boot with `nvidia.NVreg_EnableS0ixPowerManagement=1`; planned

## Conclusion
Written when status becomes `concluded`; an agent's draft waits for a human to approve it.
