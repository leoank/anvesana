---
id: EXP-20261202-rff1ca
type: experiment
schema_version: 1
title: Does anvesana monitor --csv write the same telemetry.csv as hw/monitor.py, sampled side by side on curiosity and rogue?
project: PRJ-0001
status: active            # planned | active | paused | concluded | abandoned
outcome: null             # null | positive | negative | inconclusive | infra
influenced_by: [EXP-20261127-jtq8tp]
created: 2026-12-02
author: agent:claude-anvesana-cpu-microarchitecture
protocols: []
materials: []
tags: [phase-9, monitoring, telemetry]
review: pending
---

## Question
`bench run` writes each run's `telemetry.csv` with the Python logger `hw/monitor.py`. ADR-0019
lets a Python module move to Rust only after its numbers are checked against the Python
version on the same machine. Sampled side by side once a second through idle, all-core CPU
load and (curiosity) GPU load, does `anvesana monitor --csv` give the same value in each
column as `python -m anvesana monitor`?

## Hypothesis and predictions
H1: every column the Python logger fills agrees, row by row (rows paired by timestamp,
within half a second):
- CPU utilisation within 5 percentage points (the same `/proc/stat` and Mach counters,
  sampled at slightly different instants); RAM used and total within 0.05 GB.
- `cpu_freq_mhz` within 5 % (the same `scaling_cur_freq` files).
- GPU columns (the same NVML calls): utilisation within 5 points, temperature within 1 °C,
  power within 10 %, clocks and the event-reason bitmask equal.
- `on_ac` equal.

Known differences, predicted from reading the code, that H1 does not cover:
- curiosity, `thermal_max_c` and `soc_temp_c`: Python keeps every zone above 1 °C, so it
  reports the bogus zone (2192 °C, RUN-20261127-jtz7v9); Rust drops values outside
  −40..150 °C. If so, curiosity's past Linux `telemetry.csv` files carry that value.
- rogue: Python reads no temperatures on macOS (it looks in `/sys/class/thermal`); Rust fills
  `soc_temp_c` and `thermal_max_c` from the HID sensors. Neither fills `cpu_freq_mhz` there.

If H1 is false for a column, the Rust sampler is wrong or reads a different source, and
`bench run` keeps the Python logger until it is fixed.

## Plan
1. A run script per host: start both loggers at 1 s with the same phase and stop files; idle
   30 s, all-core CPU load 40 s (`yes` per CPU), on curiosity the GPU compute suite 40 s,
   idle 30 s; stop both.
2. A comparison script pairs rows by timestamp and prints, per column, the paired count, both
   medians, and the median and largest absolute difference.
3. Run on curiosity and rogue at the same commit; record the CSVs and comparisons.

## Success criteria
Each column filled by both loggers meets its tolerance in the median, and the largest
differences fall at phase changes (sampling instants), not throughout. Then `bench run`
switches to the Rust logger where it is built, keeping the Python one as the fallback
(Windows has no Rust sampler).

## Runs
One line per run after its link, what was tried and what it showed; `yajna validate`
rejects a bare link here. Metric runs also land in results.tsv.
- [[RUN-20261202-rg4fxx]] both hosts: CPU, RAM, clock, NVML and AC columns agree (median |d| 0 on curiosity); curiosity temperatures wrong in both (Python sees only zone 9, Rust lets bogus zone 2 through), rogue RAM 0.18 GB apart (different page sets); fixed in b332eb4
- [[RUN-20261202-rt3nm5]] compute run, not yet described

## Conclusion
Written when status becomes `concluded`; an agent's draft waits for a human to approve it.
