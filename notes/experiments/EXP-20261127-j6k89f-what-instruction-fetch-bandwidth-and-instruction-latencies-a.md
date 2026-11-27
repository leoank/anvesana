---
id: EXP-20261127-j6k89f
type: experiment
schema_version: 1
title: What instruction fetch bandwidth and instruction latencies and throughputs do curiosity's X925 and A725 cores have?
project: PRJ-0001
status: active            # planned | active | paused | concluded | abandoned
outcome: null             # null | positive | negative | inconclusive | infra
influenced_by: []
created: 2026-11-27
author: agent:claude-anvesana-cpu-microarchitecture
protocols: []
materials: []
tags: [phase-8, cpu, frontend, instructions]
review: pending
---

## Question
How many bytes of instructions per cycle do curiosity's X925 and A725 cores fetch and decode,
from which code footprint each level is fed, and what are the latency and throughput of common
integer, FP and vector instructions? `characterise fetch` and `characterise instructions`
measure them; this experiment checks them against Chips and Cheese's X925 and A725 articles.

## Hypothesis and predictions
H1: the tests reproduce the published figures.
- **X925:** 10 instructions per cycle (40 B/cycle) while the code fits the 64 KiB instruction
  cache (Chips and Cheese needed 2 MiB pages for it; our code is on base pages, so the ITLB
  may lower it). Integer add 1 cycle at up to 8 per cycle (eight ALU ports); mul at up to 4
  per cycle (one multiply pipe per scheduler).
- **A725:** 5 macro-ops per cycle with no NOP fusion (20 B/cycle of NOPs) from its 64 KiB
  L1i. Integer add up to 4 per cycle (four pipes).
- If false: the generated blocks, page size or the register cap (throughput is at most 12 or
  22 chains divided by the latency) are wrong until shown otherwise.

## Plan
1. `characterise fetch` (NOP and add blocks, 1 KiB to 16 MiB) and `characterise instructions`
   (8 instructions, latency and throughput) on cpu0/cpu10 and cpu5/cpu15.
2. Compare with the articles. If the X925 falls short of 10 per cycle in L1i, retry with the
   code on huge pages.

## Success criteria
Each published figure reproduced within 10 %, or the difference explained.

## Runs
One line per run after its link, what was tried and what it showed; `yajna validate`
rejects a bare link here. Metric runs also land in results.tsv.
- [[RUN-20261127-j70twm]] compute run, not yet described
- [[RUN-20261127-j70twm]] `characterise fetch instructions` on curiosity; planned

## Conclusion
Written when status becomes `concluded`; an agent's draft waits for a human to approve it.
