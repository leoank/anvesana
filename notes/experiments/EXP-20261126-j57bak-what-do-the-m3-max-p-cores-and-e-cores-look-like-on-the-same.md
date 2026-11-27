---
id: EXP-20261126-j57bak
type: experiment
schema_version: 1
title: What do the M3 Max P-cores and E-cores look like on the same suite, and which tests does macOS prevent?
project: PRJ-0001
status: active            # planned | active | paused | concluded | abandoned
outcome: null             # null | positive | negative | inconclusive | infra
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
- [[RUN-20261127-hd7dtp]] The whole suite on rogue: P-core record and E-core record under taskpolicy; running
- [[RUN-20261127-hmzvea]] compute run, not yet described
- [[RUN-20261127-hmzvea]] The E-core pass alone after 120 s idle, with the clock at its start; running

## Conclusion
Written when status becomes `concluded`; an agent's draft waits for a human to approve it.
