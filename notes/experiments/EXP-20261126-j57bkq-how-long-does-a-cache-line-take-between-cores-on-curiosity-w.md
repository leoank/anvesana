---
id: EXP-20261126-j57bkq
type: experiment
schema_version: 1
title: How long does a cache line take between cores on curiosity, within a cluster and across its two clusters?
project: PRJ-0001
status: concluded         # planned | active | paused | concluded | abandoned
outcome: negative         # null | positive | negative | inconclusive | infra
influenced_by: [EXP-20261126-j579d9]
created: 2026-11-26
author: agent:claude-anvesana-cpu-microarchitecture
protocols: []
materials: []
tags: [phase-8, cpu, coherency, n1x, curiosity]
review: pending
---

## Question
How long does a cache line take to move between two cores on curiosity: within a cluster, and
across its two DSU-120 clusters, for each pair of core types?

## Hypothesis and predictions
H1: as on GB10: best case 50-60 ns between X925 cores of one cluster, X925 pairs better than
A725 pairs, cross-cluster several times slower, worst case about 240 ns between A725 cores on
different clusters. The 20 x 20 matrix shows four blocks. If false (uniform latencies, or a
different block structure), the CPU numbering or the interconnect differs from GB10.

## Plan
1. Compare-and-swap ping-pong between two pinned threads, one-way time = round trip / 2,
   every ordered pair, 5 repeats, median; line offsets 0 and 64 within a 128 B block.
2. Heatmap with cluster and core-type boundaries.

## Success criteria
A full matrix with under 5 % repeat-to-repeat spread per cell and its block structure explained.

## Runs
One line per run after its link, what was tried and what it showed; `yajna validate`
rejects a bare link here. Metric runs also land in results.tsv.
- [[RUN-20261127-1ddv2v]] compute run, not yet described
- [[RUN-20261127-1ddv2v]] Four blocks: 28-44 ns within a cluster, 82-97 across; about half GB10's figures with the same definition; repeats spread up to 200 % (2 ms repeats, no warm-up), so not usable as is
- [[RUN-20261127-1zjsyw]] Method version 2: 360 of 380 cells within 5 % (worst 12 %). Within a cluster 23-41 ns (X925 pairs 23-30, A725 39-41), across 84-101; still about half GB10's 50-60 and about 200 ns, with the same one-way definition
- [[RUN-20261127-1zjsyw]] compute run, not yet described
- [[RUN-20261127-2f6vsn]] compute run, not yet described
- [[RUN-20261127-2f6vsn]] The waiting loop is not the gap: an immediate retry moves pairs by -17 to +32 % with no consistent direction; both forms stay about half GB10's figures

## Conclusion
Draft by agent:claude-anvesana-cpu-microarchitecture, for the author to approve.

Negative on H1's numbers; the structure is as on GB10:
- **The matrix.** From [[RUN-20261127-1zjsyw]], method version 2: 360 of 380 cells within 5 %
  between repeats (worst 12 %). That is just short of the criterion; the cells over 5 % are
  mostly cross-cluster pairs.
- **Blocks.** Four blocks, by cluster:
  - Within a cluster: X925 pairs 23-30 ns, mixed pairs 28-34 ns, A725 pairs 39-41 ns.
  - Across clusters: 84-101 ns. X925 pairs are fastest; pairs ending on an A725 of the other
    cluster are slowest.
  - Where in its 256-byte block the value sits (byte 0 or 64) makes no difference.
- **Against GB10.** The latencies are about half of what Chips and Cheese published for GB10:
  50-60 ns best within a cluster and about 200 ns across. Two causes are ruled out:
  - The definition: it is the same, half the round trip, in their Linux and Windows tools.
  - Our pausing waiting loop: [[RUN-20261127-2f6vsn]].
  What remains is the machines themselves (an N1X laptop against a DGX Spark: firmware,
  interconnect clocks), or a difference in their runs we cannot see. This experiment cannot
  tell which.
- **Method.** 2 ms repeats from idle cores spread up to 200 % ([[RUN-20261127-1ddv2v]]).
  Method version 2 warms both threads for 50 ms and runs 200 000 round trips per repeat.

For the project: curiosity's core-to-core figures stand as measured, with GB10's as a
reference only. The cross-cluster cost (3 times within a cluster) is the number that matters
for placing threads.
