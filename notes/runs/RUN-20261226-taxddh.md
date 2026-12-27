---
id: RUN-20261226-taxddh
type: run
schema_version: 1
kind: bench               # bench | compute | assembly | calibration
project: PRJ-0001
experiment: EXP-20261226-taxbtq
asks: 'Each part tried by hand: keyboard light, camera, microphone, headphones, HDMI, tablet mode before and after a sleep'                # what was tried; with found:, its line in lists
found: null               # what it showed
protocols: []
status: planned           # planned | in_progress | done | aborted
created: 2026-12-26
author: agent:claude
script: notes/runs/RUN-20261226-taxddh/run.py           # executable that re-creates this run, relative to the repo root
---

## Notes
The answers are Ank's; the script adds the device names, the microphone's loudness, HDMI's modes and
the count of completed sleeps. The voice recording stays in memory and is deleted.

## Reproduce
Run `script` from the repo root in the project's dev shell at `commit`; it must produce the
same outputs. Note here what it cannot control.

## Checklist
- [ ] Run it with headphones, an HDMI screen and its cable at hand
- [ ] Record with `yajna run record --outputs`
