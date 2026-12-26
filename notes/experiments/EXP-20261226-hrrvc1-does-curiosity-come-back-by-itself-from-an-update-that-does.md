---
id: EXP-20261226-hrrvc1
type: experiment
schema_version: 1
title: Does curiosity come back by itself from an update that does not boot, and can a new kernel or driver be tried for one boot?
asks: Does curiosity come back by itself from an update that does not boot, and can a new kernel or driver be tried for one boot?                # what it asks; with found:, its line in lists
found: null               # what came of it, written when it is concluded
project: PRJ-0001
status: active            # planned | active | paused | concluded | abandoned
outcome: null             # null | positive | negative | inconclusive | infra
influenced_by: []
created: 2026-12-26
author: agent:claude
protocols: []
materials: []
tags: [updates, curiosity]
---

## Question
curiosity updates itself: comin deploys each new commit and CI does not build this machine
([[PHS-20261222-ffbyee]], *Updates 1*). A kernel or NVIDIA driver that hangs, or that leaves the
screen black, is the default at every boot until somebody picks an older entry in the menu. Can it
come back by itself, and can a kernel or driver be tried without becoming the default?

What reading showed (2026-12-26): systemd-boot can count boots and skip an entry that failed
(NixOS `bootCounting`, off here); comin keeps the booted system and three others in the menu; the
disk's key is bound to PCR 7, which a new kernel does not change; and only a change of D-Bus stops a
live switch, so a new NVIDIA driver's libraries would be put under the module still running.

## Hypothesis and predictions
- H1: with two tries per entry, a system that hangs in the initrd is left after two forced
  power-offs, and the last good one starts without a hand on the menu. Deploying the same system
  again, as comin does when it restarts, does not bring it back. If false, it is started a third time.
- H2: with a check of the login screen before `boot-complete.target`, a system that boots without
  a desktop is not called good and is left after two boots. If false, its counter is removed.
- H3: a system put in the menu under a profile of its own and chosen with `bootctl set-oneshot`
  starts once; the default is back at the next boot, after a power cut or a hang too.
- H4: with the driver's version as a switch inhibitor, a live switch to another driver is refused
  (comin then makes it a boot deployment, by its source). If false, it is switched to.

## Plan
1. [[RUN-20261226-hrrwzc]]: H1 to H4 in virtual machines, with curiosity's nixpkgs. The desktop is a
   stand-in there; two tests run side by side.
2. On curiosity: the real check of the login screen, in a good boot; then a trial of a system that
   differs only in name, and one forced power-off in it.

## Success criteria
All four hold in step 1, and step 2 starts the trial once and comes back to the default. Otherwise
it does not go into curiosity's configuration.

## Runs
Listed from each run's `asks:` and `found:`; metric runs also land in
results.tsv. Notes on the runs as a whole go here.

## Conclusion
Written when status becomes `concluded`; an agent's draft waits for a human to approve it.
