---
id: EXP-20261126-j57awm
type: experiment
schema_version: 1
title: What are the latency and bandwidth curves of curiosity's X925 and A725 cores in each cluster, and does the 8 MB vs 16 MB L3 asymmetry show?
project: PRJ-0001
status: active            # planned | active | paused | concluded | abandoned
outcome: null             # null | positive | negative | inconclusive | infra
influenced_by: [EXP-20261126-j579v6]
created: 2026-11-26
author: agent:claude-anvesana-cpu-microarchitecture
protocols: []
materials: []
tags: [phase-8, cpu, memory, n1x, curiosity]
review: pending
---

## Question
curiosity's CPU is two clusters of five Cortex-X925 and five Cortex-A725 (A725 first in each
cluster: cpus 0-4 and 10-14), with 8 MiB of L3 on cluster 0 and 16 MiB on cluster 1 per
sysfs. What are each core type's latency and bandwidth curves in each cluster, and do the L3
asymmetry and the asymmetric external bandwidth Chips and Cheese found on GB10 show on this
laptop?

## Hypothesis and predictions
H1: curiosity matches GB10 (same dies) within 10 %:
- Latency as in [[EXP-20261126-j579v6]]; DRAM latency well below Strix Halo's 140 ns.
- One-core read bandwidth: X925 64 B/cycle from L1, about 90 GB/s from L3, 38 GB/s from DRAM;
  A725 48 B/cycle from L1, about 55 GB/s from L3, 26 GB/s from DRAM.
- Cluster 1 reads over 100 GB/s from DRAM, cluster 0 clearly less; a 1:1 read/write mix
  raises both.
If false, the laptop's power limits or firmware (MSI mode, NVPCF) shape the numbers; the
run records the MSI mode and power source.

## Plan
1. `anvesana characterise memory` pinned to cpu0, cpu5, cpu10, cpu15: latency (4 KiB and THP)
   and read/write/copy bandwidth against size.
2. All cores of each cluster, then both clusters: private and shared arrays.
3. Latency under load: one X925 measuring while other cores of the cluster generate bandwidth.
4. Records stored as ART pages; curves compared with the article's.

## Success criteria
Complete curves per core type and cluster with every plateau and step explained, and each
GB10 figure confirmed or a difference explained.

## Runs
One line per run after its link, what was tried and what it showed; `yajna validate`
rejects a bare link here. Metric runs also land in results.tsv.
- [[RUN-20261127-1ddvet]] compute run, not yet described
- [[RUN-20261127-1ddvet]] Latency L1-L3 within 0-11 % of GB10 and DRAM 116-139 ns; one-thread read matches GB10 except A725 L1 (32 vs 48 B/cycle); DRAM read cluster 0 56, cluster 1 86, all 108 GB/s: asymmetric as on GB10, cluster 1 below the predicted 100+
- [[RUN-20261127-210epq]] compute run, not yet described
- [[RUN-20261127-210epq]] A725 L1 read: 47.4 B/cycle with single ldr q (GB10 48) against 32 with ldp q pairs; X925 64 either way. The gap was our kernel; characterise reads with single loads from bandwidth method version 2
- [[RUN-20261127-j70s6y]] compute run, not yet described
- [[RUN-20261127-j70s6y]] Many-thread copy and latency under load; planned

## Conclusion
Written when status becomes `concluded`; an agent's draft waits for a human to approve it.
