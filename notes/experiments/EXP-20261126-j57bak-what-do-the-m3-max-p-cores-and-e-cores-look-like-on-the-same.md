---
id: EXP-20261126-j57bak
type: experiment
schema_version: 1
title: What do the M3 Max P-cores and E-cores look like on the same suite, and which tests does macOS prevent?
project: PRJ-0001
status: concluded         # planned | active | paused | concluded | abandoned
outcome: positive         # null | positive | negative | inconclusive | infra
influenced_by: [EXP-20261126-j5790q]
created: 2026-11-26
author: agent:claude-anvesana-cpu-microarchitecture
protocols: []
materials: []
tags: [phase-8, cpu, apple, macos, rogue]
review: pending
---

## Question
rogue is an Apple M3 Max (10 P-cores, 4 E-cores, 16 KiB pages, 128 B lines beyond L1). What do
its P- and E-cores look like on the same suite, and which tests does macOS prevent or
degrade (no affinity, no unprivileged PMU, no user huge pages)?

## Hypothesis and predictions
H1: every single-core test runs on both core types through QoS placement; the core-to-core
matrix, per-cluster bandwidth and huge-page comparisons cannot be done on macOS. We expect
P-core L1D 128 KiB at 3 cycles, a 16 MiB L2 shared by the P-cluster, a reorder window well
above X925's, and E-core L1D 64 KiB with a 4 MiB shared L2. If QoS placement fails
([[EXP-20261126-j5790q]]), the E-core results rest on per-slice labelling.

## Plan
1. Topology from `sysctl hw.perflevel*`.
2. Memory, OoO, frontend and instruction-rate tests per QoS class.
3. List each test as complete, degraded (why) or impossible on macOS.

## Success criteria
A record per core type and a written list of what macOS prevents.

## Runs
One line per run after its link, what was tried and what it showed; `yajna validate`
rejects a bare link here. Metric runs also land in results.tsv.
- [[RUN-20261127-hb7gaa]] compute run, not yet described
- [[RUN-20261127-hb7gaa]] `taskpolicy -c background` keeps a one-thread process on the E-cores at a steady 2.41-2.49 GHz (`-b` throttles to about 1 GHz; 4 threads under the clamp starve); single-thread E-core tests run that way (ADR-0027)
- [[RUN-20261127-hd7dtp]] compute run, not yet described
- [[RUN-20261127-hd7dtp]] The whole suite: P-cores steady at 3.5-3.7 GHz with nearly every repeat kept; the clamped E-cores ran near 1 GHz for the first tests, so most E-core repeats were dropped
- [[RUN-20261127-hmzvea]] compute run, not yet described
- [[RUN-20261127-hmzvea]] The E-core pass after idle: the clamped clock still wanders (1.35-2.28 GHz at the start, near 1.0 for later tests); `analyse_m3.py` combines both E-core records, using only clock-checked points

## Conclusion
Draft by agent:claude-anvesana-cpu-microarchitecture, for the author to approve.

Positive: there is a record per core type, and the list of what macOS prevents is below. The
E-core record is partial: only clock-checked points are used. Figures are from
`m3-analysis.txt` ([[RUN-20261127-hmzvea]]); cycles are at the clock measured around each point.

**P-cores (3.5-3.7 GHz):**
- **Latency:** L1 4.0 cycles (H1 predicted 3), L2 25 cycles (16 MiB), SLC about 61 ns, DRAM
  116 ns at 1 GiB.
- **Bandwidth, one thread:** L1 read 46 B/cycle (169 GB/s), write 31 B/cycle, DRAM read 83 GB/s.
  Ten P-core threads read 42 GB/s from DRAM and all 14 threads 83 GB/s (not clock-checked).
- **Store-to-load forwarding:** 4.7 cycles exact, 5.0 for every other overlap, including
  partial ones.
- **TLB, 16 KiB pages:** 4 cycles to 160 pages, 10-12 cycles from 207, then a gradual climb,
  and 60+ past 3000 pages.
- **BTB:** 1 cycle per taken branch until the chain is about 4-5 KiB of code at every spacing
  (1024 branches 4 B apart, 76 at 64 B), then 2-3 cycles, and about 11 at 64 B spacing past
  the instruction cache.
- **Return stack:** 50 entries (2.1 cycles per call to depth 50, about 20 beyond).
- **Direction predictor:** a capacity similar to the X925's (64 branches stay cheap to pattern
  length 1024).
- **Out-of-order:** not resolved. A full window raises the trip only about 1.5 times, so the
  edges (load 143, FP scheduler 160) are uncertain, and the NOP curve has no step by 1600.
  "A reorder window well above X925's" is consistent with this but not shown.

**E-cores** (about 2.45 GHz under `taskpolicy -c background`, partial):
- **Latency:** L1 4.3 cycles (64 KiB), L2 49 cycles (4 MiB), DRAM 145 ns.
- **Bandwidth:** L1 read 31 B/cycle and write 16 B/cycle. DRAM read reads 3 GB/s at 1 GiB,
  likely the clamp limiting memory traffic rather than the core.
- **Forwarding:** 5.1-5.3 cycles, any overlap.
- **TLB:** steps near 160 and 2000 pages, as on the P-cores.
- **BTB:** the same 4-5 KiB fast region as the P-cores.
- **Return stack:** a step near 41-51 (fewer clean points).
- **Direction predictor:** similar to the P-cores.
- **Out-of-order:** too few repeats kept.

**What macOS allows, degrades or prevents:**
- **Complete:** P-core single-thread latency (base pages), bandwidth, forwarding, TLB, BTB,
  return stack, direction.
- **Degraded:**
  - Every E-core test. Only a clamped process reaches the E-cores, and its clock wanders
    between 1 and 2.5 GHz; 25-75 % of repeats are dropped.
  - Multi-threaded bandwidth: threads cannot be pinned, so repeats are not clock-checked and
    per-cluster groups cannot be formed.
  - The out-of-order tests on M3: a method limit, not macOS.
- **Impossible:**
  - Core-to-core latency: no affinity.
  - Huge-page latency: no user huge pages.
  - Multi-threaded E-core tests: clamped threads starve.
  - The PMU without root: not tried.

For the project: rogue gives a full P-core characterisation and a partial E-core one. The
open method question is the out-of-order edge on cores whose window does not double the
trip time.
