# ADR-0023: Measure memory latency with a long-pattern pointer chase in assembly, on huge pages where the OS allows, and read each level inside its plateau

Status: accepted (pending review in REV-20261126-hzca32)
Date: 2026-11-26
Rests on: EXP-20261126-j579v6

## Context
A pointer chase through one random cycle over the cache lines is Chips and Cheese's basic
latency method. On curiosity it measured L1 and L2 correctly, but both Cortex-X925 and
Cortex-A725 showed L2-like latency out to 8-32 MiB (RUN-20261126-jd1z33): their correlation
prefetcher learns a chain that repeats the same addresses every lap. Chips and Cheese's
`longpattern` test moves to the next 8-byte slot of the line each lap. The Rust and assembly
kernels gave the same numbers. Transparent huge pages removed the TLB cost (0.9 ns at L2
sizes, 17-27 ns at DRAM).

Alternatives considered:
- **The simple chain.** Wrong past L2 on current Arm cores.
- **Chips and Cheese's slot rotation.** The order repeats, only the offset changes.
- **A new random chain per lap.** Rebuilding costs more than the measurement at large sizes.
- **Reading cache sizes from curve "edges".** A randomly replaced cache does not step at its
  capacity, so edges misplace levels by 20-150 %.

## Decision
- **Chain.** `latency::Pattern::Long` is the default: every 8-byte slot of every line gets
  its own random order, and the slots are joined into one cycle. The simple pattern stays
  available, since the gap between the two shows the prefetcher.
- **Kernels.** Assembly, one dependent load per instruction.
- **Pages.** Linux sweeps on THP (`MADV_HUGEPAGE`, with the huge share read back from
  `smaps`) and records a base-page sweep beside it. macOS records base pages only.
- **Reading the curve.** Reports give each level's latency inside its plateau: L1 at half
  its size; a later level at 3/4 of its size, or the geometric mean with the level before
  when the two are close. Cycles use a clock measured on the same core.

## Consequences
- curiosity's L1, L2 and L3 agree with the published GB10 figures within 0-11 % (RUN-20261126-jm8p7b).
- A chain now touches every 8-byte slot of the region, so building one costs 8x the
  writes of the simple chain (16x with 128 B lines).
