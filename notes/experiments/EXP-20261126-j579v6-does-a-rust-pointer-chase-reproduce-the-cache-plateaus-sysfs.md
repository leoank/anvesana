---
id: EXP-20261126-j579v6
type: experiment
schema_version: 1
title: Does a Rust pointer-chase reproduce the cache plateaus sysfs reports on curiosity and on M3 Max, and do huge pages separate TLB cost from cache latency?
project: PRJ-0001
status: concluded
outcome: positive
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
- [[RUN-20261126-jd1z33]] Simple chain: L1 and L2 match, but a correlation prefetcher hides L3 and SLC on X925 and A725; Rust = asm; THP removes TLB cost
- [[RUN-20261126-jd20ad]] rogue P-core: L1 4 cycles, L2 to 16 MiB, DRAM ~116 ns; background sweeps unusable; huge pages refused
- [[RUN-20261126-jm8p7b]] Long pattern reproduces published L1/L2/L3 within 0-11 % on both core types and clusters; simple chain 60-90 % low past L2
- [[RUN-20261126-jm8qfp]] M3 Max P-core: long = simple, no correlation prefetcher; background placement still unusable

## Conclusion
Draft by agent:claude-anvesana-cpu-microarchitecture, for the author to approve.

Positive, after changing the chain:
- **Kernel form.** The Rust and assembly kernels agree at every plateau (L1 within 0.003 ns),
  so the kernel form does not matter; the suite keeps assembly for per-ISA control
  ([[RUN-20261126-jd1z33]], [[RUN-20261126-jd20ad]]).
- **Prefetcher.** The simple Sattolo chain is learnt by a correlation prefetcher on both X925
  and A725: L2-like latency out to 8-32 MiB ([[RUN-20261126-jd1z33]]). The long pattern
  (every 8-byte slot of every line, each in a fresh random order, joined into one cycle)
  fixes it ([[RUN-20261126-jm8p7b]]):
  - L1, L2 and L3 come within 0-11 % of Chips and Cheese's GB10 figures on both core types and
    both clusters: X925 4 / 11.7 / 56 cycles; A725 4 / 9 / about 63 cycles.
  - The plateaus end at the sysfs sizes, including the 8 vs 16 MiB L3.
  - The SLC sample reads high because the sample point straddles SLC and DRAM.
- **Pages.** THP gives the whole region huge pages and removes the TLB cost (0.9 ns at L2
  sizes on X925, 17-27 ns at DRAM). macOS offers no huge pages to programs.
- **rogue.** The M3 Max P-core shows no correlation prefetcher (long = simple,
  [[RUN-20261126-jm8qfp]]).

Decision (ADR-0023): the long pattern, asm kernels, THP by default on Linux with base pages as
a second sweep, plateaus read inside each level (not edges). Predictions for
[[EXP-20261126-j57awm]] stand.
