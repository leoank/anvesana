---
id: EXP-20261226-sm9r30
type: experiment
schema_version: 1
title: Why does curiosity's deepest idle state draw 15 W in Linux when Windows sleeps in it at 0.3 W?
asks: Why does curiosity's deepest idle state draw 15 W in Linux when Windows sleeps in it at 0.3 W?                # what it asks; with found:, its line in lists
found: null               # what came of it, written when it is concluded
project: PRJ-0001
status: active           # planned | active | paused | concluded | abandoned
outcome: null             # null | positive | negative | inconclusive | infra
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

## Plan
1. [[RUN-20261226-sma0sq]]: Windows' sleep report.
2. [[RUN-20261226-sma2zc]]: s2idle with and without the system state, 4 GB reserved. About 12 minutes. Answers H1.
3. If H1 is false: record each device's power state just before the s2idle loop, compare with what
   Windows lists, and pick the devices to test one at a time. Look first for a newer NVIDIA
   kernel or driver that changes this path.

H1 is false ([[RUN-20261226-sma2zc]], 15.3 W): the reservation makes no difference. Step 3 is next.

## Success criteria
A named cause, shown by a change that takes s2idle under 2 W, or by a test that rules out what is in
Linux's hands.

## Runs
Listed from each run's `asks:` and `found:`; metric runs also land in
results.tsv. Notes on the runs as a whole go here.

## Conclusion
Written when status becomes `concluded`; an agent's draft waits for a human to approve it.
