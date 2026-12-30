---
id: RUN-20261230-rfxfst
type: run
schema_version: 1
kind: compute               # bench | compute | assembly | calibration
project: PRJ-0001
experiment: EXP-20261230-rfxeyn
asks: "what does n1x-sleep-log record for good and bad sleeps in daily use?"                # what was tried; with found:, its line in lists
found: null               # what it showed
protocols: []
status: planned           # planned | in_progress | done | aborted
created: 2026-12-30
author: agent:claude
script: notes/runs/RUN-20261230-rfxfst/run.sh           # executable that re-creates this run, relative to the repo root
---

## Notes

The service runs on every sleep once it is deployed; the script collects what it wrote.

## Reproduce
Run `script` from the repo root in the project's dev shell at `commit`; it must produce the
same outputs. Note here what it cannot control.

## Checklist
- [ ] 
