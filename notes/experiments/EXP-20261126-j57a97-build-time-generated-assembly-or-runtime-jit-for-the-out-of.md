---
id: EXP-20261126-j57a97
type: experiment
schema_version: 1
title: "Build-time generated assembly or runtime JIT for the out-of-order structure and branch tests: which builds and runs on Linux and macOS (W^X)?"
project: PRJ-0001
status: concluded
outcome: positive
influenced_by: []
created: 2026-11-26
author: agent:claude-anvesana-cpu-microarchitecture
protocols: []
materials: []
tags: [phase-8, cpu, ooo, codegen, methodology]
review: pending
---

## Question
The out-of-order window tests (Henry Wong's method: two cache-missing loads separated by N
filler instructions), the BTB, branch-history and return-stack tests need a different code
body for every data point. Chips and Cheese generate C and assembly ahead of time with a C#
tool. Should anvesana generate assembly at build time (`build.rs` emitting `global_asm!`) or
emit machine code at run time (an executable mapping; `MAP_JIT` with
`pthread_jit_write_protect_np` and `sys_icache_invalidate` on macOS)?

## Hypothesis and predictions
H1: run-time emission works on both OSes for an unsigned command-line binary and is the better
choice. We expect a 1024-point ROB sweep at build time to produce on the order of 10 MB of
code per test kind and to slow every build, while run-time emission takes microseconds per
data point; and identical timings (within 2 %) from both forms of the same test. If macOS
refuses executable mappings or icache maintenance is unreliable, the tests are generated at
build time with a coarser N grid.

## Plan
1. Probe `jit`: emit an aarch64 function of N `nop`s and `ret` at run time, and a ROB test
   (two chained cache-missing loads with N `nop`s between), on curiosity and rogue; call them.
2. The same ROB test as `global_asm!` for N in {32, 256, 512}; compare timings.
3. Generate 1024 ROB functions at build time; record build time and binary size.

## Success criteria
Run-time emitted tests run on both OSes with the same timings as the static ones within
2 %, or the build-time costs are acceptable; the choice recorded as an ADR.

## Runs
One line per run after its link, what was tried and what it showed; `yajna validate`
rejects a bare link here. Metric runs also land in results.tsv.
- [[RUN-20261126-jd20va]] Run-time code matches built-in within 2-3 % (one outlier from the prefetcher); A725 window edge at N = 224 as published
- [[RUN-20261126-jd20dh]] MAP_JIT code runs on macOS; 1024 built-in functions cost only 1.4 s and 4.4 MiB; M3 P-core NOP window edge at N = 1392

## Conclusion
Draft by agent:claude-anvesana-cpu-microarchitecture, for the author to approve.

Both approaches work, and H1's cost argument was wrong:
- **Run-time code.** It runs on Linux (mprotect + cache maintenance) and on macOS (`MAP_JIT`,
  write protection per thread, `sys_icache_invalidate`) for an unsigned binary. It matches
  built-in code within 2-3 % on curiosity ([[RUN-20261126-jd20va]]; one outlier from the
  prefetcher found in [[EXP-20261126-j579v6]]) and within rogue's ~5 % noise
  ([[RUN-20261126-jd20dh]]). Emission takes 17-90 us per function.
- **Built-in code.** 1024 functions took only 1.4 s and 4.4 MiB to build, far less than
  predicted.

Run-time generation is chosen (ADR-0024) because the planned tests multiply code variants:
- each structure test needs several filler kinds;
- the branch tests need spacing x count grids;
- the instruction-rate table needs arbitrary instruction templates.

Building those at compile time would grow with every test, while run-time generation keeps
one generator.

**Side results.** The A725's window edge falls at N = 224, Chips and Cheese's ROB size. The
X925's NOP edge at N = 960 and the M3 P-core's at N = 1392 go to [[EXP-20261126-j57bhy]] and
[[EXP-20261126-j57bak]]. The ROB tests must use the long chain pattern.
