---
id: EXP-20261126-j579d9
type: experiment
schema_version: 1
title: Which timer and clock-normalisation give cycle-accurate CPU microbenchmarks without perf counters on curiosity (N1X) and rogue (M3 Max)?
project: PRJ-0001
status: concluded         # planned | active | paused | concluded | abandoned
outcome: positive         # null | positive | negative | inconclusive | infra
influenced_by: []
created: 2026-11-26
author: agent:claude-anvesana-cpu-microarchitecture
protocols: []
materials: []
tags: [phase-8, cpu, methodology, timer, clock]
review: pending
---

## Question
Chips and Cheese report latencies in ns and in cycles, with cycles derived from a clock
measured by a chain of dependent adds; their CPU tools time with `gettimeofday` and long loops.
We cannot count cycles without the PMU: curiosity has `perf_event_paranoid=4` (no
unprivileged `perf_event_open`), and macOS needs root and the private `kpc` interface. Which
timer (`cntvct_el0` read directly, `clock_gettime(CLOCK_MONOTONIC_RAW)`,
`mach_absolute_time`, Rust's `Instant`) has the resolution and call cost we need, and does a
dependent-add chain give each core type's clock closely enough to convert ns into cycles?

## Hypothesis and predictions
H1: the generic timer is fine and the add chain recovers the clock.
- `CNTFRQ_EL0` is 1 GHz on curiosity and 24 MHz on rogue; `Instant::now()` costs under 50 ns,
  so timed regions of 10 ms or more need no cycle counter.
- The add chain (one dependent `add` per cycle) gives, pinned to each core: X925 4.004 GHz
  (cluster 1) and 3.9 GHz (cluster 0, per Chips and Cheese's GB10 article), A725 2.808 GHz;
  on rogue P-cores about 4.05 GHz and E-cores about 2.75 GHz. Spread across 20 repeats under 1 %.
- If false (the clock ramps during the measurement, the chain is not one add per cycle, or the
  spread is several %), cycle figures need the PMU (root `perf_event_open` on Linux) or a
  calibration taken inside every measurement.

## Plan
1. `anvesana-sys` probe `clock`: read `CNTFRQ_EL0`; measure the call cost and granularity of
   each timer (10^6 back-to-back reads, min/median delta).
2. Add chain in inline asm, 10^8 dependent adds, 20 repeats, after a 200 ms warm-up; pinned to
   every CPU on curiosity (`sched_setaffinity`), and on rogue in QoS user-interactive and
   background threads.
3. Clock ramp: the first 300 ms after a 1 s sleep in 1 ms slices, to size the warm-up.
4. On curiosity, as root, count cycles with `perf_event_open` over the same chain and compare.

## Success criteria
A clock per core type with under 1 % spread across repeats that matches `cpuinfo_max_freq`
within 2 % on curiosity (and agrees with the root PMU count), a warm-up length, and the timer
choice recorded as an ADR.

## Runs
One line per run after its link, what was tried and what it showed; `yajna validate`
rejects a bare link here. Metric runs also land in results.tsv.
- [[RUN-20261126-jd1xjn]] Every CPU's add-chain clock within 2 % of sysfs, spread at most 1.3 %; counter 1 GHz; ramp 7-13 ms
- [[RUN-20261126-jd1ywq]] P-core add chain 3.61 GHz sustained (spread 5 %), not 4.05; background thread unsteady at 1.1 GHz
- [[RUN-20261126-jd1ygf]] Root PMU count: exactly 1.000 adds per cycle on A725 and X925 of both clusters; PMU clock equals the add-chain clock to 4 digits

## Conclusion
Draft by agent:claude-anvesana-cpu-microarchitecture, for the author to approve.

Positive on curiosity; on rogue the clock is measured, not assumed:
- **Timer.** `cntvct_el0` (1 GHz on curiosity, 24 MHz on rogue) read after an `isb` costs
  23.6 ns; `Instant` 45 ns. Timed regions of 10 ms or more need no cycle counter
  ([[RUN-20261126-jd1xjn]]).
- **Add chain.** The root PMU count shows exactly one add per cycle on both core types, and
  the clock from the chain equals the PMU's to 4 digits ([[RUN-20261126-jd1ygf]]). Every CPU
  on curiosity runs within 2 % of `cpuinfo_max_freq`; spread across repeats is at most 1.3 %,
  slightly over the 1 % criterion, from repeats taken while the clock was still ramping.
  Unlike Chips and Cheese's GB10, cluster 0's X925s also reach 4.0 GHz.
- **Warm-up.** The ramp from idle takes 7-13 ms, but cpu0 was still slow after 200 ms in one
  run, so a warm-up alone is not enough; checking the clock at each repeat is.
- **rogue.** The P-core sustains 3.61 GHz (slices up to 4.04), not 4.05, with 5 % spread;
  macOS results carry the clock measured with them (ADR-0025).

Decision (ADR-0026): time with the generic counter, convert ns into cycles with the add-chain
clock measured on the same core, bracketing each repeat, and drop repeats off the core's
clock. The PMU stays an optional root-only cross-check.
