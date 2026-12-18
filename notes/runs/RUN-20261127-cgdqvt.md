---
id: RUN-20261127-cgdqvt
type: run
schema_version: 1
kind: compute               # bench | compute | assembly | calibration
project: PRJ-0001
experiment: EXP-20261126-j57bhy
protocols: []
status: done              # planned | in_progress | done | aborted
created: 2026-11-27
author: agent:claude-anvesana-cpu-microarchitecture
script: notes/runs/RUN-20261127-cgdqvt/run.sh         # executable that re-creates this run, relative to the repo root
commit: fea802a6f9703399f5a9dd21bfbb1ed040660c40
host: curiosity
outputs:
  - path: notes/runs/RUN-20261127-cgdqvt/out/analysis.txt
    sha256: 38c3cee5c7ede041a0e30566894a55c5810d9b21b1b87160d4c5aedd425cad32
  - path: notes/runs/RUN-20261127-cgdqvt/out/fp-load-fine-cpu15.json
    sha256: a264800ce1c1a2e3c4c83391b49178befeabec5744444e5407508ac6f86282bd
  - path: notes/runs/RUN-20261127-cgdqvt/out/fp-load-fine-cpu5.json
    sha256: b7ff1d5001f1f924ea3395b0422fcabcba55f7cfcb169f6975cbd6e9d7553016
  - path: notes/runs/RUN-20261127-cgdqvt/out/mixed-load-cpu0.json
    sha256: 524a685c9b0ed1e02786f8ee85c438bbbb28caf773a2fe5a226b83d9be0b8e9a
  - path: notes/runs/RUN-20261127-cgdqvt/out/mixed-load-cpu10.json
    sha256: 07d70433c7a6b713c89f185d64ccace56a63835f907f999d8cd34840e284d8f6
  - path: notes/runs/RUN-20261127-cgdqvt/out/mixed-load-cpu15.json
    sha256: 1c6af66b5e0d040f23ff8873f6fb9eb51192453af7e52714a4b6eb1e9b64e7c5
  - path: notes/runs/RUN-20261127-cgdqvt/out/mixed-load-cpu5.json
    sha256: 114371e1a1fa0714948da74bf952a01c3e1e500903b69ff259e08ff7e13d734a
asks: 'Load queues: X925 edge at N = 383 (FP loads in steps of 1'
found: mixed loads agree), A725 between 209 and 216 (mixed loads, above both register files)
---

## Notes
`out/*.json` and `out/analysis.txt`.
- **X925 load queue: edge at N = 383 on both clusters.** FP loads in steps of 1 give one miss
  up to N = 382 (143-162 ns) and two at 384 (241-255 ns). Mixed loads stop at 384 too (steps
  of 8), so it is the queue, not a register file: about 384 loads in flight, counting the two
  chase loads.
- **A725 load queue: edge between N = 209 and 216 on both clusters** (steps of 8: one miss to
  208, two from 216). That is above both register edges (integer 165, FP 192) and far below
  their combined ~357 that mixed destinations allow, so it is the load queue: about 210-216.

## Reproduce
Run `script` from the repo root in the project's dev shell at `commit`; it must produce the
same outputs. Note here what it cannot control.

## Checklist
- [x] Run on curiosity from the repo root in the dev shell, then `yajna run record`
