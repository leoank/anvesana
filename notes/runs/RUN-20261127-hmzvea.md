---
id: RUN-20261127-hmzvea
type: run
schema_version: 1
kind: compute               # bench | compute | assembly | calibration
project: PRJ-0001
experiment: EXP-20261126-j57bak
protocols: []
status: done              # planned | in_progress | done | aborted
created: 2026-11-27
author: agent:claude-anvesana-cpu-microarchitecture
script: notes/runs/RUN-20261127-hmzvea/run.sh         # executable that re-creates this run, relative to the repo root
commit: 0516d18a5482d82ab0a00563fb63d7ad7b88a362
host: rogue
outputs:
  - path: notes/runs/RUN-20261127-hmzvea/out/e-cores/characterise.json
    sha256: abe2d2349d919009cc65097ca3cce28388892479f877eea0e4cb9ca73c21f252
  - path: notes/runs/RUN-20261127-hmzvea/out/e-cores/report.html
    sha256: d0bcb179cc38029482e5c69aee2fcadc74767f6b0cc3ca82e115c664e1615b0c
  - path: notes/runs/RUN-20261127-hmzvea/out/clock-start.json
    sha256: bc3dc25957a8af955a1803cb99e107423830bdd4a8c98749bc0332a9742bb756
  - path: notes/runs/RUN-20261127-hmzvea/out/analysis.txt
    sha256: 4f3019a434bb09a4aa956ff895c0f542f84e90bb0c75260254d2a7e0daa7e68d
  - path: notes/runs/RUN-20261127-hmzvea/out/m3-analysis.txt
    sha256: 882bb6c5c3af4fc3ff330f46942c36c197dd43b7141c46fae3f0b58930d34da0
  - path: notes/runs/RUN-20261127-hmzvea/out/power.txt
    sha256: 14726fc52ddf54b166819a66551cc819147724eae55b3e45b20676b0545c7234
asks: 'The E-core pass after idle: the clamped clock still wanders (1.35-2.28 GHz at the start, near 1.0 for later tests)'
found: '`analyse_m3.py` combines both E-core records, using only clock-checked points'
---

## Notes
The E-core record (`out/e-cores`), a 30 s clock trace (`clock-start.json`), `analysis.txt`,
and `m3-analysis.txt` from `analyse_m3.py`. `analyse_m3.py` combines this run with
RUN-20261127-hd7dtp: for each E-core test it takes the record that kept more repeats, and it
uses only points with a kept repeat.
- **Idle does not fix it.** After 120 s idle the clamped E-core clock already wandered
  between 1.35 and 2.28 GHz in 1 s slices. The latency and bandwidth tests ran at 2.45 GHz
  this time; ooo, btb, ras and direction ran mostly near 1.0 GHz.
- The add chain measures adds per wall-clock second, so under the clamp it shows the CPU
  time macOS gives the thread as much as the core's clock. The clock check drops the affected
  repeats; that is what it is for.

## Reproduce
Run `script` from the repo root in the project's dev shell at `commit`; it must produce the
same outputs. Note here what it cannot control.

## Checklist
- [ ] Run on rogue from the repo root in the dev shell, then `yajna run record`
