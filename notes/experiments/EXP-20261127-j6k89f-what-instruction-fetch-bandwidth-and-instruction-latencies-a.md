---
id: EXP-20261127-j6k89f
type: experiment
schema_version: 1
title: What instruction fetch bandwidth and instruction latencies and throughputs do curiosity's X925 and A725 cores have?
project: PRJ-0001
status: concluded         # planned | active | paused | concluded | abandoned
outcome: positive         # null | positive | negative | inconclusive | infra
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
- [[RUN-20261127-j70twm]] X925 10 instructions per cycle to 64 KiB, A725 5; X925 8 adds and 4 muls per cycle, A725 4 and 2; FP 5.1 per cycle on the X925, 2 on the A725; latencies add 1, mul 2, fadd 2, fmul 3

## Conclusion
Draft by agent:claude-anvesana-cpu-microarchitecture, for the author to approve.

Positive: every published figure reproduced ([[RUN-20261127-j70twm]]).
- **X925 decode:** 10 instructions per cycle (40 B/cycle of NOPs) while the code fits the
  64 KiB L1i. This holds on base pages too; Chips and Cheese needed 2 MiB pages.
- **A725 decode:** 5 per cycle with no NOP fusion (20 B/cycle).
- **Integer:**
  - X925: 8 adds per cycle (eight ALU ports) and 4 multiplies (one multiply pipe per
    scheduler).
  - A725: 4 adds per cycle (four pipes).
- **Measured beyond the predictions:**
  - The A725 keeps 5 instructions per cycle from its L2, up to 256-430 KiB of code.
  - The X925 drops to about 20.5 B/cycle from its L2.
  - FP and vector throughput: X925 5.1-5.2 per cycle for every operation, A725 2.0.
  - Latencies on both: add 1, mul 2, fadd 2, fmul 3, FMA 2 through the accumulator.
- **Open:** whether the X925's 5.1 FP operations per cycle is five pipes or six held back
  elsewhere.

For the project: `characterise fetch` and `instructions` are validated against published
figures on two core types.
