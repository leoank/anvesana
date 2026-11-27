---
id: RUN-20261127-cgdqvt
type: run
schema_version: 1
kind: compute               # bench | compute | assembly | calibration
project: PRJ-0001
experiment: EXP-20261126-j57bhy
protocols: []
status: planned           # planned | in_progress | done | aborted
created: 2026-11-27
author: agent:claude-anvesana-cpu-microarchitecture
script: notes/runs/RUN-20261127-cgdqvt/run.sh         # executable that re-creates this run, relative to the repo root
---

## Notes
Planned. An A725 mixed-load edge above 192 is its load queue (or the two register files together, if near 357).

## Reproduce
Run `script` from the repo root in the project's dev shell at `commit`; it must produce the
same outputs. Note here what it cannot control.

## Checklist
- [ ] Run on curiosity from the repo root in the dev shell, then `yajna run record`
