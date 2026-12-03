---
id: RUN-20261203-qethzp
type: run
schema_version: 1
kind: compute               # bench | compute | assembly | calibration
project: PRJ-0001
experiment: EXP-20261203-qedsce
protocols: []
status: planned           # planned | in_progress | done | aborted
created: 2026-12-03
author: agent:claude
script: notes/runs/RUN-20261203-qethzp/run.sh           # executable that re-creates this run, relative to the repo root
---

## Notes

Baseline arm of [[EXP-20261203-qedsce]]: today's boot (s2idle, 615.78.08,
`EnableS0ixPowerManagement: 0`), one suspend of `SECS` (900) seconds on battery, woken by
the ACPI time-and-alarm device's DC timer. Run by Ank in the GNOME session, charger
unplugged, lid open, on a desk. The script records the boot it ran under in `out/env.txt`.

Not controlled: battery level and temperature, what GNOME and the network did around the
suspend, the EC's update rate of the charge counter (read for two minutes after the resume
for that reason).

## Reproduce
Run `script` from the repo root in the project's dev shell at `commit`; it must produce the
same outputs. Note here what it cannot control.

## Checklist
- [ ] Run on battery, lid open, 15 min
- [ ] Record with `yajna run record --outputs`
