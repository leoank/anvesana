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

Revised after RUN 2 (2026-12-03, 22:50). Correction to *What is known going in*: the
cpuidle list shows only the CPU-local states, but NVIDIA's kernel (Ubuntu delta,
`drivers/acpi/processor_idle.c`) builds the firmware's hierarchical `_LPI` (cluster and
system levels) into generic power domains with PSCI OS-initiated mode, and this boot logs
`ACPI: hierarchical LPI coordination enabled`. In s2idle each CPU's
`acpi_idle_lpi_enter_s2idle` asks its domain for its deepest state. So the question is
whether the cluster and system states are entered, rejected by the firmware, or entered
and still shallow; their counters are in debugfs (`/sys/kernel/debug/pm_genpd/*/idle_states`,
root only). The same delta has the PEP's role in `mtk_pwrap` (NVDA6210): I2C, SPI, PCIe and
the audio front end power their SSPM domains down through it in suspend; the six xHCI
controllers do not call it. The USB4 resource release it makes once xHCI has bound (which
NVIDIA's comment says otherwise blocks the deepest suspend state) does fire on every boot.

4. Probe: before and after a 2-min s2idle woken by the DC timer, as root, the power-domain
   idle-state counters (usage, rejected) and summary, per-CPU s2idle entries and wakeup
   sources; also 2 min awake with the screen blanked, as the idle reference the screen-on
   one is not. Decides between 5 and 6.
5. If the system state is never entered or is rejected: find what holds it (the DPMT's
   76 device constraints against Linux's device states at suspend; the USB domains are the
   first suspects), powering candidates down through `mtk_pwrap`'s sysfs before a suspend.
6. If it is entered and the draw stays high: `deep`, staged with `pm_test` (devices,
   platform, processors, core; each resumes by itself after 5 s) before one real `deep`
   with the DC timer, the charge counter saved to disk first so that a forced restart
   still tells slept (low drain) from hung (high drain).

Revised after the probe (2026-12-03, 23:45): the system state is entered in s2idle and the
draw is still 9-11 W above awake idle with the screen off, so suspend adds power rather than
failing to save it. Before `deep`:

7. Find the stage that adds it with the kernel's suspend test (`pm_test` freezer, devices,
   platform, held 180 s each) against awake and a real s2idle, all in one run
   ([[RUN-20261203-t2x1yw]]).

Revised after the stage test (2026-12-04, 03:11): [[RUN-20261203-t2x1yw]] measured nothing.
Its battery counter was stalled near full, and its 180-s holds tripped systemd's 3-min
service watchdogs. The rerun ([[RUN-20261204-3fm6df]]) has service watchdogs off, 90-s holds
in two rounds, a busy-CPU awake control for the holds' own spin, and a start only at 95 % or
less with the counter seen moving.

Revised after the stage rerun (2026-12-07, 16:55): [[RUN-20261204-3fm6df]] clears the drivers
and the LPS0 calls; the draw comes in the s2idle loop, with the firmware's deep idle states.

8. s2idle with LPI-1 disabled on every CPU, so the cluster, package and system states are
   never entered ([[RUN-20261207-jbm6zx]]). If that drops toward awake idle, the deep
   states are the cost; then look for a way to keep s2idle out of the system state alone.

Revised after the core-off test (2026-12-07, 19:00): [[RUN-20261207-jbm6zx]] puts ~6 W on the
deep idle hierarchy in s2idle. The system state's _LPI latency and residency are
0xFFFFFFFF us (never chosen awake), and NVIDIA's kernel lets a domain state be disabled at
runtime (debugfs `state_disable`, honoured by s2idle).

9. s2idle with the system state alone disabled, and with system and package disabled
   ([[RUN-20261207-mp9ez2]]). If the first drops to awake idle or below, keeping s2idle out
   of the system state is the fix to carry, until the firmware's system state works.

## Success criteria

A sleep power in watts for each arm from the charge counter (not from upower's percentage),
with the timer wake confirmed, and a decision on which arm to keep or what to try next.
Done when either suspend draws under ~2 W or the remaining draw has a named cause.

## Runs
One line per run after its link, what was tried and what it showed; `yajna validate`
rejects a bare link here. Metric runs also land in results.tsv.
- [[RUN-20261203-qethzp]] baseline, 615.78.08 with S0ix off: 15.8 W in a 17.5-min s2idle against 12.2 W awake; H1 holds; the DC timer woke it 149 s late (or something else did)
- [[RUN-20261203-r4y7tj]] S0ix arm: 18.7 W asleep with `nvidia.NVreg_EnableS0ixPowerManagement=1`, no drop (H2 fails); the DC timer woke it 25 s late
- [[RUN-20261203-s98261]] probe: awake 11.5 W screen on, 7.2 W screen off, so s2idle adds 9-11 W; s2idle does reach the system power domain's state (1845 entries, 16 rejected), which awake idle never uses (sleep-phase snapshot lost to an expired sudo timestamp)
- [[RUN-20261203-t2x1yw]] the suspend stages held 180 s each (`pm_test` freezer, devices, platform) against awake and a real s2idle: no figures (counter stalled near full; the holds tripped systemd's service watchdogs; platform and s2idle failed to freeze on a hung n1x-pen); freezer and devices hold and resume cleanly
- [[RUN-20261204-3fm6df]] the stage test again: freezer 6.8 W, devices 9.9 W, platform 6.2 W against 7.4 W awake, real s2idle 15.5 W; the 9 W is in the s2idle loop, which sits in the system domain's state ~0.51 s at a time
- [[RUN-20261207-jbm6zx]] s2idle 13.2 W with the deep idle states, 7.2 W with LPI-1 disabled (no cluster/package/system states, 48 C instead of 60); the DC timer then never wakes it (keyboard did)
- [[RUN-20261207-mp9ez2]] s2idle 15.4 W as usual, 6.6 W with only the system state disabled (genpd `state_disable`), 6.1 W with system and package disabled: the firmware's system state costs ~9 W

## Conclusion
Written when status becomes `concluded`; an agent's draft waits for a human to approve it.
