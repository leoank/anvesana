# ADR-0024: Generate the code for structure-size, branch and instruction-rate tests at run time

Status: accepted (pending review in REV-20261126-hzca32)
Date: 2026-11-26
Rests on: EXP-20261126-j57a97

## Context
Henry Wong's out-of-order tests, the BTB, direction-predictor and return-stack tests and an
instruction throughput and latency table need different code for every data point. Chips and
Cheese generate it ahead of time with a C# tool. The experiment found:
- **Run-time generation** works on Linux (`mprotect` and cache maintenance by `dc cvau` /
  `ic ivau`) and on macOS (`MAP_JIT`, `pthread_jit_write_protect_np`,
  `sys_icache_invalidate`). It matches built-in code within 2-3 % and costs 17-90 us per
  function.
- **Built-in generation** is cheaper than predicted: 1024 functions took 1.4 s and 4.4 MiB.

## Decision
`anvesana-sys::exec` maps generated code. Each test family has a small encoder (`a64` first,
x86-64 when an x86 machine can check it) and emits one function per data point at run time.
A few built-in functions remain as a cross-check of the generator.

## Consequences
- **One generator per family.** It serves any N, filler kind or instruction template,
  without growing the binary or the build.
- **Hardened runtime.** A macOS binary signed with the hardened runtime would need the
  `com.apple.security.cs.allow-jit` entitlement; the Nix-built CLI is not signed that way.
- **Encoder bugs.** These fail at run time instead of at build time; unit tests check
  encodings against the assembler's.
