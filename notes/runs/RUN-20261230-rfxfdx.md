---
id: RUN-20261230-rfxfdx
type: run
schema_version: 1
kind: compute               # bench | compute | assembly | calibration
project: PRJ-0001
experiment: EXP-20261228-shz468
asks: "does it wake when the power button is pressed while waking, with GNOME's action for it set to nothing?"                # what was tried; with found:, its line in lists
found: "yes, five of five, with 10 presses recorded between the lid opening and 5 s after"               # what it showed
protocols: []
status: done           # planned | in_progress | done | aborted
created: 2026-12-30
author: agent:claude
script: notes/runs/RUN-20261228-shz5mb/run.py           # executable that re-creates this run, relative to the repo root
commit: 220adefd6e7968bd82e7844c327f3c35fead4eb8
host: curiosity
outputs:
  - path: notes/runs/RUN-20261230-rfxfdx/results.jsonl
    sha256: d5fece581a2cb82173f6b6512922e3951aceba17ed1f1c251bcab4cf8cc75db7
---

## Notes

Run as `run.py button`, by Ank, on battery. GNOME's `power-button-action` was "suspend" when it hung; set to "nothing"
on 2026-12-30 before this run.

Slept 20 to 33 s each, one entry into the deepest state each time. The journal has a press in every round: three of the
rounds had more than one, and two had one at the moment the lid opened. The sleeps were short, and both hangs followed
about 11 to 12 h, so this supports H4 without proving it: the same presses with the action at "suspend" were not tried,
as a hang needs a forced power-off.

## Reproduce
Run `script` from the repo root in the project's dev shell at `commit`; it must produce the
same outputs. Note here what it cannot control.

## Checklist
- [ ] 
