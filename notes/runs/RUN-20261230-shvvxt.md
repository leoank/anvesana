---
id: RUN-20261230-shvvxt
type: run
schema_version: 1
kind: compute               # bench | compute | assembly | calibration
project: PRJ-0001
experiment: EXP-20261230-shvtg8
asks: "what do the keyboard light, a white screen and the Keyball cost, one at a time?"                # what was tried; with found:, its line in lists
found: "the keyboard light on full white costs 5.5 W, twice over; the Keyball 0.5 W; the white screen was not tested, the terminal ignored it"               # what it showed
protocols: []
status: done           # planned | in_progress | done | aborted
created: 2026-12-30
author: agent:claude
script: notes/runs/RUN-20261230-shvvxt/run.py           # executable that re-creates this run, relative to the repo root
commit: 5736464bd4dfba79c5f3567de993ba54247c7be0
host: curiosity
outputs:
  - path: notes/runs/RUN-20261230-shvvxt/results.json
    sha256: 659f27719518e297bace044e438d02e7a091b07c9ac789e25012e1c77bf94869
---

## Notes

Medians of 20 s: light on 15.59 and 15.67 W, off 10.08 and 10.04; then 10.19 and 10.15 with the screen meant to be white and
black, and 9.65 with the Keyball out. CPU 0.7-0.8 % throughout. Ank saw the screen turn neither white nor black, so those
two readings are only repeats of the one before.

## Reproduce
Run `script` from the repo root in the project's dev shell at `commit`; it must produce the
same outputs. Note here what it cannot control.

## Checklist
- [ ] 
