---
id: RUN-20261226-hrrwzc
type: run
schema_version: 1
kind: compute               # bench | compute | assembly | calibration
project: PRJ-0001
experiment: EXP-20261226-hrrvc1
asks: 'Do boot counting, a desktop check, a one-shot trial and a driver inhibitor do what H1-H4 say, in virtual machines?'                # what was tried; with found:, its line in lists
found: 'All four hold: 8 checks for the fallback and 8 for the trial pass'               # what it showed
protocols: []
status: done           # planned | in_progress | done | aborted
created: 2026-12-26
author: agent:claude
script: notes/runs/RUN-20261226-hrrwzc/run.sh           # executable that re-creates this run, relative to the repo root
commit: f298e309e910e32381cd0ddcf3e695c3879c9225
host: curiosity
outputs:
  - path: notes/runs/RUN-20261226-hrrwzc/out/fallback.txt
    sha256: 71986743ca81b0f3830473efb8a2729419ffcf350735893f37a2977f953567ca
  - path: notes/runs/RUN-20261226-hrrwzc/out/trial.txt
    sha256: b742a399b015e0fb39eb845e92742bb7ff935a042f4166136fdcf03470a3e275
---

## Notes
Both tests pass, in 3 min 44 s. After two forced power-offs in a hang the last good system started,
and deploying the hanging one again left its entry marked bad (`+0-2`). A system without a desktop
kept its counter and was left after two boots. A one-shot trial gave way to the default after a
power cut and after a hang. The switch to another driver version was refused.

- The desktop is a stand-in here. The real check (`desktop-came-up.sh`) was run by hand on curiosity:
  good in 4 s, and failing when made to look for a process that is not there. Not tried: a boot in
  which the screen really stays black.
- comin is not in the test. That it turns such a switch into a boot deployment, and keeps the
  booted system in the menu, is read from its source (0.15.0).
- The menu is on one partition here; curiosity has /efi and /boot.
- Two earlier attempts are not counted: one did not evaluate, one waited 50 minutes for a message
  that went to the wrong console. The script now has time limits.

## Reproduce
Run `script` from the repo root in the project's dev shell at `commit`; it must produce the
same outputs. Note here what it cannot control.

