---
id: EXP-20261126-j57a97
type: experiment
schema_version: 1
title: "Build-time generated assembly or runtime JIT for the out-of-order structure and branch tests: which builds and runs on Linux and macOS (W^X)?"
project: PRJ-0001
status: planned           # planned | active | paused | concluded | abandoned
outcome: null             # null | positive | negative | inconclusive | infra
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

## Conclusion
Written when status becomes `concluded`; an agent's draft waits for a human to approve it.
