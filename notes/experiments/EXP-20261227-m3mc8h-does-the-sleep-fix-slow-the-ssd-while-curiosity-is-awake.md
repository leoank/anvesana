---
id: EXP-20261227-m3mc8h
type: experiment
schema_version: 1
title: Does the sleep fix slow the SSD while curiosity is awake?
asks: Does the sleep fix slow the SSD while curiosity is awake?                # what it asks; with found:, its line in lists
found: "No sign of it: with the link setting on, reads take 0.07 ms on the performance profile. The balanced profile is what slows them, to 0.54 ms"               # what came of it, written when it is concluded
project: PRJ-0001
status: concluded           # planned | active | paused | concluded | abandoned
outcome: negative             # null | positive | negative | inconclusive | infra
influenced_by: [EXP-20261226-sm9r30]
created: 2026-12-27
author: agent:claude
protocols: []
materials: []
tags: [suspend, ssd]
review: pending
---

## Question

The sleep fix ([[EXP-20261226-sm9r30]]) turns on the SSD link's power states through `n1x-nvme-link`. Two are
used only when the SSD is shut down (PCI-PM L1.1 and L1.2). The third, ASPM L1, lets the link doze between
requests while the machine is awake, and it was off before. With it on, the first look at the disk gave
1,675 random 4K reads a second, one at a time (0.60 ms), and 769 MB/s in sequence; Windows had 12,030
(0.08 ms) and 4,058 MB/s. There is no Linux measurement from before the fix.

## Hypothesis and predictions
- H1: waking the link costs each request time. With ASPM L1 off, single 4K reads take less than half as long.
  If true, the module should leave ASPM L1 off; L1.2 for the sleep should not need it, but a sleep must show it.
- H2: the link is not it. Both settings read alike, and the time goes to the SSD's own power states,
  encryption or the CPU. The test reads the raw SSD, so encryption and btrfs are out of it: fast raw reads
  would point at those.

## Plan
1. [[RUN-20261227-m3mdym]]: read the raw SSD with ASPM L1 on, off, on, off. One minute, as root, reads only.

Changed before it ran: the baseline's smoke test read six times faster on the performance profile with the
link setting unchanged, so the run compares the two profiles instead, without root.

## Success criteria
The two rounds of each setting agree within 20 %, and the difference between the settings is larger or clearly absent.

## Runs
Listed from each run's `asks:` and `found:`; metric runs also land in
results.tsv. Notes on the runs as a whole go here.

## Conclusion
The sleep fix is not what slows the SSD. With its link setting on, a single 4K read takes 0.07 ms on the
performance profile, about as on Windows, and 0.54 ms on balanced ([[RUN-20261227-m3mdym]]). The profiles
differ only in the CPUs' energy preference (0 against 127), so the everyday balanced profile makes the SSD
about eight times slower for single small reads and three times slower for large ones. That profile was
there before the sleep fix. ASPM L1 off was not measured; a small cost from it stays possible.

For the project: the fix can go in as it is, and the balanced profile is worth tuning.
