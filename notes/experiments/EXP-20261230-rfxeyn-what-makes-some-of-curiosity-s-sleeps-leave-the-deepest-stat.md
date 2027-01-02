---
id: EXP-20261230-rfxeyn
type: experiment
schema_version: 1
title: What makes some of curiosity's sleeps leave the deepest state twice a second and draw 20 W?
asks: What makes some of curiosity's sleeps leave the deepest state twice a second and draw 20 W?                # what it asks; with found:, its line in lists
found: null               # what came of it, written when it is concluded
project: PRJ-0001
status: active           # planned | active | paused | concluded | abandoned
outcome: null             # null | positive | negative | inconclusive | infra
review: pending
influenced_by: [EXP-20261226-sm9r30, EXP-20261228-shz468]
created: 2026-12-30
author: agent:claude
protocols: []
materials: []
tags: [phase-10, suspend, power]
---

## Question

[[EXP-20261226-sm9r30]] found that the SSD's PCIe link kept the chip out of its deepest state, and with the link's L1.2
allowed a night drew 0.34 W in one unbroken stay. On 2026-12-30 a sleep by the lid, 07:50 to 11:30, took the battery from
80 to 9 %, about 20 W. The deepest state had been entered 25,946 times over that boot's three sleeps, about every half
second of the bad one, which is the pattern from before the fix. The next sleep, in the same boot, drew about 0.3 W. What
differs in a bad sleep?

## Hypothesis and predictions
- H1: the SSD or its link was not in the state the fix gives it. If true, a bad sleep's kernel messages show the drive
  above D3hot, or its link settings off, and a good one's do not.
- H2: another PCI device's link does the same thing: the card reader and Wi-Fi have every link state off too, as the
  firmware leaves them. If true, that device's power state differs between bad and good sleeps.
- H3: something else interrupts it (USB, Bluetooth, the embedded controller). If true, the PCI states are the same and one
  interrupt's count grows with the entries.

- H5 (added 2027-01-01, from [[RUN-20261230-rfxfst]]): the Logitech receiver. All four bad sleeps had it plugged in and no
  sleep without it was bad. If true, sleeps with it in enter the deepest state about twice a second and sleeps with
  it out once. The two good sleeps with it in began within 10 s of a wake, which this does not explain yet.

  As put, H5 is false: plugged in is not enough ([[RUN-20270101-qgmcm3]]).
- H6 (added 2027-01-01): what the receiver is for. In the four bad sleeps the lid was closed on a desktop in use; in the
  two good ones with the receiver in the machine had woken by itself after an hour or more, so the mouse was idle, as it was
  in the test. If true, moving the mouse up to the sleep makes it bad and switching it off makes it good. Against it: the
  bad sleeps stayed bad for hours, so the state would have to be fixed as the sleep begins.

  [[RUN-20270101-qv8cv1]]: the mouse in use makes it bad, but switching it off 30 s before does not make it good. So
  (H7) the receiver stays in another state once its mouse has been used, until it is plugged in again or the machine
  wakes with the mouse idle. If true, unplugging it logically before each sleep makes them all good.

  [[RUN-20270101-r5krya]]: it does, and so does only taking away the receiver's right to wake the laptop
  (`power/wakeup`). The latter is now a udev rule in `nixosModules.n1x`; left: a long sleep with it deployed.

## Plan
1. n1x-sleep-log (`nix/n1x-sleep-log.py`, a service in `nixosModules.n1x`): before and after every sleep, the entries into
   the deepest state, the battery, the PCI and USB devices' states and the interrupts.
2. [[RUN-20261230-rfxfst]]: use the laptop as usual until a bad sleep, then compare it with the good ones.
3. [[RUN-20270101-qgmcm3]]: four short sleeps, the receiver out, in, out, in. Answers H5.
4. [[RUN-20270101-qv8cv1]]: four short sleeps with the receiver in, the mouse in use, off, in use, off. Answers H6.
5. [[RUN-20270101-r5krya]]: six short sleeps, the mouse used before each, with two ways around it. Answers H7.

## Success criteria
A difference that every bad sleep has and no good one does, then a change that removes it.

## Runs
Listed from each run's `asks:` and `found:`; metric runs also land in
results.tsv. Notes on the runs as a whole go here.

## Conclusion
Written when status becomes `concluded`; an agent's draft waits for a human to approve it.
