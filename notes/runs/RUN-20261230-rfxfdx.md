---
id: RUN-20261230-rfxfdx
type: run
schema_version: 1
kind: compute               # bench | compute | assembly | calibration
project: PRJ-0001
experiment: EXP-20261228-shz468
asks: "does it wake when the power button is pressed while waking, with GNOME's action for it set to nothing?"                # what was tried; with found:, its line in lists
found: null               # what it showed
protocols: []
status: planned           # planned | in_progress | done | aborted
created: 2026-12-30
author: agent:claude
script: notes/runs/RUN-20261228-shz5mb/run.py           # executable that re-creates this run, relative to the repo root
---

## Notes

Run as `run.py button`, by Ank, on battery. GNOME's `power-button-action` was "suspend" when it hung; set to "nothing"
on 2026-12-30 before this run.

## Reproduce
Run `script` from the repo root in the project's dev shell at `commit`; it must produce the
same outputs. Note here what it cannot control.

## Checklist
- [ ] 
