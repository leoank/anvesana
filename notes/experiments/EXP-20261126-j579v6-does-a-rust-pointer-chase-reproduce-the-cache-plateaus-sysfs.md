---
id: EXP-20261126-j579v6
type: experiment
schema_version: 1
title: Does a Rust pointer-chase reproduce the cache plateaus sysfs reports on curiosity and on M3 Max, and do huge pages separate TLB cost from cache latency?
project: PRJ-0001
status: planned           # planned | active | paused | concluded | abandoned
outcome: null             # null | positive | negative | inconclusive | infra
influenced_by: [EXP-20261126-j579d9]
created: 2026-11-26
author: agent:claude-anvesana-cpu-microarchitecture
protocols: []
materials: []
tags: [phase-8, cpu, memory, latency, methodology]
review: pending
---

## Question
Chips and Cheese's latency curve is a pointer chase through a random cyclic permutation
(Sattolo), one element per cache line, swept from 2 KiB to 1 GiB, with optional huge pages to
separate TLB misses from cache latency. Does the same chase written in Rust reproduce the
cache sizes sysfs reports on curiosity (L1D 64 KiB; L2 2 MiB on X925, 512 KiB on A725; L3
8 MiB on cpus 0-9 and 16 MiB on cpus 10-19) and on rogue, must the loop be assembly, and do
huge pages (THP by `madvise` on curiosity, 4 KiB base pages; 16 KiB pages on macOS) remove
the TLB step?

## Hypothesis and predictions
H1: a plain Rust loop over `read_volatile` matches an assembly `ldr x, [x]` loop within a
cycle, and the plateaus fall at the sysfs sizes. Expected (Chips and Cheese, GB10):
- X925: L1 4 cycles (about 1.0 ns), L2 12 cycles (about 3 ns), L3 about 56 cycles (about 14 ns),
  then the 16 MiB SLC at about 42 ns.
- A725: L1 4 cycles (about 1.4 ns), L2 9 cycles (3.2 ns), L3 above 21 ns.
- With 4 KiB pages latency steps up past L1 DTLB reach (X925 96 entries = 384 KiB, A725 48 =
  192 KiB) and again past the L2 TLB; with THP those steps shrink or vanish.
If the Rust loop is a cycle or more slower at L1, or its plateaus blur, the kernels are
assembly.

## Plan
1. Probe `latency`: sizes from 4 KiB to 1 GiB in quarter-octave steps, line size from sysfs
   (64 B; 128 B on Apple), Rust and asm kernels, 4 KiB pages and THP (checked through
   `AnonHugePages` in `/proc/self/smaps`), 5 repeats, median.
2. Pinned to cpu0 (A725, cluster 0), cpu5 (X925, cluster 0), cpu10 and cpu15 (cluster 1); on
   rogue in user-interactive and background QoS.
3. Compare with the 8 B-stride variant to detect a pointer prefetcher.

## Success criteria
Plateau edges within 10 % of the sysfs sizes, per-level latency within 15 % of Chips and
Cheese's figures for the same cores, and a decision on kernel form and page handling recorded
as an ADR.

## Runs
One line per run after its link, what was tried and what it showed; `yajna validate`
rejects a bare link here. Metric runs also land in results.tsv.

## Conclusion
Written when status becomes `concluded`; an agent's draft waits for a human to approve it.
