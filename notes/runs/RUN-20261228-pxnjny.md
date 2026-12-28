---
id: RUN-20261228-pxnjny
type: run
schema_version: 1
kind: compute               # bench | compute | assembly | calibration
project: PRJ-0001
experiment: EXP-20261228-pxnjhh
asks: "fio through btrfs and LUKS: one and many requests, with and without waiting for writes"                # what was tried; with found:, its line in lists
found: "32 requests at a time reach the rated class, 6.5 GB/s read and 5.0 GB/s written, through btrfs and LUKS; the test is slow because it sends one and waits"               # what it showed
protocols: []
status: done              # planned | in_progress | done | aborted
created: 2026-12-28
author: agent:claude
script: notes/runs/RUN-20261228-pxnjny/run.py           # executable that re-creates this run, relative to the repo root
commit: 92268b0099f4e58f46f0c561521254353d8f0a5b
host: curiosity
outputs:
  - path: notes/runs/RUN-20261228-pxnjny/results.json
    sha256: c8a3f8ef5b599880c3aa73d3ee6f0e02b53c7a903712f6e692ba4b7924b4c053
---

## Notes

## Reproduce
Run `script` from the repo root in the project's dev shell at `commit`; it must produce the
same outputs. Note here what it cannot control.

## Checklist
- [x] run
