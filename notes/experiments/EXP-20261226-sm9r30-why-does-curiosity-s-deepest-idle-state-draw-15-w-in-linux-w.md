---
id: EXP-20261226-sm9r30
type: experiment
schema_version: 1
title: Why does curiosity's deepest idle state draw 15 W in Linux when Windows sleeps in it at 0.3 W?
asks: Why does curiosity's deepest idle state draw 15 W in Linux when Windows sleeps in it at 0.3 W?                # what it asks; with found:, its line in lists
found: "The SSD's PCIe link, which the firmware leaves without power states: with L1.2 allowed and the SSD shut down, 0.34 W over a night; EFI variables then cannot be written until a restart"   # what came of it, written when it is concluded
project: PRJ-0001
status: concluded           # planned | active | paused | concluded | abandoned
outcome: positive             # null | positive | negative | inconclusive | infra
influenced_by: [EXP-20261203-qedsce]
created: 2026-12-26
author: agent:claude
protocols: []
materials: []
tags: [suspend, power]
review: pending
---

## Question
[[EXP-20261203-qedsce]] kept Linux out of the firmware's system idle state, because suspend drew 15.4 W
in it and 6.6 W without it. Windows' own report ([[RUN-20261226-sma0sq]]) shows this machine asleep at
0.29 W for 2.5 h, 98 % of it in the hardware's deepest state. So the firmware can do it. What does
Linux leave on, or not ask for, before it goes there?

Known differences, none tested as the cause:
- Every Linux measurement had 64 GB reserved for the GPU; Windows slept with 4 GB (4082 MB in the report).
- Linux leaves the state every 0.51 s ([[RUN-20261204-3fm6df]]); Windows had only seconds of activity.
- Windows' report lists the GPU, the PCIe root ports, NVMe and USB4 as devices it tracks for sleep, and
  the GPU was active for 7 s of 2.5 h. What state Linux leaves each of them in is not recorded.

## Hypothesis and predictions
- H1: the 64 GB reservation is the cost. If true, s2idle with the system state allowed now draws well
  under the 6.6 W of the state disabled. If false, it is near 15 W again. I expect false: nothing
  ties the reservation to it but that it differed.
- H2: a device Linux leaves powered (the GPU first) keeps the SoC's supplies up, and the state then
  costs more than it saves. If true, putting that device in its low-power state brings the draw down.
- H3: the 0.51 s wakes are the cost. Against it: [[RUN-20261204-3fm6df]] put the energy in the state.
- H4 (added 2026-12-27, from the reading below): the SSD's PCIe link holds the SoC up. The firmware
  leaves every link power state off, so with the drive asleep its link stays in plain L1. If true,
  s2idle with PCI-PM L1.2 allowed on that link, and the drive shut down, draws under 2 W and leaves the
  system state a handful of times, not twice a second. If false, it stays near 15 W.

## Plan
1. [[RUN-20261226-sma0sq]]: Windows' sleep report.
2. [[RUN-20261226-sma2zc]]: s2idle with and without the system state, 4 GB reserved. About 12 minutes. Answers H1.
3. If H1 is false: record each device's power state just before the s2idle loop, compare with what
   Windows lists, and pick the devices to test one at a time. Look first for a newer NVIDIA
   kernel or driver that changes this path.

H1 is false ([[RUN-20261226-sma2zc]], 15.3 W): the reservation makes no difference. Step 3 is next.

Revised after reading (2026-12-27). Step 3 is replaced by [[RUN-20261227-1afv9t]], which answers H4:

- The same laptop model with the same BIOS, on another kernel (omacom/omarchy issue 21590): 17.5 W and
  about two wakes a second, 1.8 W with the SSD shut down for s2idle, 0.69 W over 9 h once MSI's EC
  service was bound too, which our patch 0003 already does. Its kernel allows L1.2 on the SSD's link.
- omarchy-pkgs pull 991, on an ASUS ProArt P14: with no link states the SoC's power manager was woken by
  PCIe all through the sleep; with L1.2 allowed, 0.77 W over 7.3 h.
- Here the SSD's link has every state off. The nvme driver shuts the drive down because of that
  (`pcie_aspm_enabled()` is false; the journal of [[RUN-20261226-sma2zc]] has it starting afresh at
  resume), so the quirk alone should change nothing, and L1.2 alone would keep the drive up. Both go in.
- Not worth the update for this: NVIDIA's kernel 1028 against our 1022. By their sources, its sleep
  changes since are about waking (lid, USB, EINT), the watchdog and CPU hotplug.
- Left aside unless H4 fails: the "BestPerf" setting NVIDIA's driver writes at boot, and the USB4
  routers, which have no driver here.

H4 holds in a short sleep: 0.43 W with the link's L1.2 allowed, 14.9 W without ([[RUN-20261227-1afv9t]],
[[RUN-20261227-1rn4sh]]). And over a night:
0.34 W for 7.2 h. The fix is now `nixosModules.n1x`'s default. A sleep by the lid on a system built
from it (2026-12-27, 17:01 to 17:53) took the battery from 95 to 94 %, about 1 W at most, in one
unbroken stay. The deployed system did the same (19:49 to 20:40): 90 % before and after, 0.4 W at most.

It has a cost: after a stay in the deepest state the firmware refuses writes to EFI variables until a
restart. Refused twice after the night, accepted after a restart, refused again after the lid sleep.
After [[RUN-20261227-1afv9t]] (10 minutes at 15 W, then only 17 s with the link allowed) a write still worked.

## Success criteria
A named cause, shown by a change that takes s2idle under 2 W, or by a test that rules out what is in
Linux's hands.

## Runs
Listed from each run's `asks:` and `found:`; metric runs also land in
results.tsv. Notes on the runs as a whole go here.

## Conclusion
The SSD's PCIe link is the cause (H4). The firmware leaves its power states off, so with the drive
asleep the link stays in plain L1 and takes the SoC out of its deepest state twice a second, at 15 W
([[RUN-20261227-1afv9t]]). With L1.2 allowed on that link and the SSD shut down, the same state draws
0.43 W over 9 minutes and 0.34 W over a 7.2-hour night, in one unbroken stay ([[RUN-20261227-1rn4sh]]);
Windows draws 0.29 W ([[RUN-20261226-sma0sq]]). The 64 GB reservation is not the cause (H1 false,
[[RUN-20261226-sma2zc]]); H2 and H3 were not tested on their own.

For the project: the deepest state is now the default in `nixosModules.n1x`, and the old workaround
(about 6 W) stays behind `n1x.s2idleSystemState = false`. The cost is that Linux cannot write EFI
variables after such a sleep until a restart. Why the firmware does that is not known.
