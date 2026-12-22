---
id: EXP-20261222-fj9379
type: experiment
schema_version: 1
title: Does curiosity's encrypted restic backup to teraraid restore to the same files?
asks: Does curiosity's encrypted restic backup to teraraid restore to the same files?                # what it asks; with found:, its line in lists
found: null               # what came of it, written when it is concluded
project: PRJ-0001
status: active            # planned | active | paused | concluded | abandoned
outcome: null             # null | positive | negative | inconclusive | infra
influenced_by: []
created: 2026-12-22
author: agent:claude
protocols: []
materials: []
tags: [backup, curiosity]
---

## Question
curiosity had no backup ([[PHS-20261222-ffbyee]]). neusis now has one
(`modules/machines/_curiosity/backup.nix`): restic, encrypting on the laptop, writing Ank's work
to teraraid3 over SMB. A backup nobody has restored is a guess: does it give the same files
back, from that share?

## Hypothesis and predictions
- H1: the paths and excludes hold all the work and nothing else. A restore matches the live
  files by hash, except those changed since, and every missing file falls under an exclude. If
  false, files differ or are missing without a reason.
- H2: restic works over teraraid's SMB from curiosity: init, backup, prune, check and restore
  succeed. If false, locking, renames or permissions fail on the share.

## Plan
1. [[RUN-20261222-fj94x6]]: a rehearsal with neusis's own paths and excludes, to a temporary
   local repository (H1).
2. [[RUN-20261222-fj95yj]]: after the deploy, the real unit, restored from teraraid (H2).
3. A restore on another machine (rogue), from the share and the agenix password alone.

## Success criteria
No differing file and no unexplained missing one, in steps 1 and 2; step 3 restores at least
one repository that opens. Otherwise the backup does not count as one.

## Runs
Listed from each run's `asks:` and `found:` (ADR-0056); metric runs also land in
results.tsv. Notes on the runs as a whole go here.

## Conclusion
Written when status becomes `concluded`; an agent's draft waits for a human to approve it.
