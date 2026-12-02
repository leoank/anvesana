# ADR-0026: Time with the generic counter and convert to cycles with the add-chain clock measured on the same core

Status: accepted (pending review in REV-20261126-hzca32)
Date: 2026-11-26
Rests on: EXP-20261126-j579d9

## Context
Chips and Cheese report latencies in ns and in cycles. Cycle counts need the PMU, which
needs root on curiosity (`perf_event_paranoid=4`) and the private `kpc` interface on macOS.
The suite must run unprivileged on both.

Measured:
- **Timer.** `cntvct_el0` runs at 1 GHz on curiosity and 24 MHz on rogue and costs 23.6 ns
  per read with the `isb`; Rust's `Instant` costs 45 ns.
- **Add chain.** Root PMU counts show exactly one dependent add per cycle on X925 and A725;
  the clock from the chain equals the PMU clock to 4 digits.
- **Clock is not fixed.** It ramps for 7-13 ms from idle, one core was still slow 200 ms
  in, and rogue's P-core wanders by 5 %.

Alternatives considered:
- **PMU cycles everywhere.** Most accurate, but needs root on both OSes.
- **Nominal clock from sysfs or the spec.** Wrong on rogue by 11 % and blind to ramps.
- **One clock measurement per run.** Misses repeats taken while the clock moves.

## Decision
- Time regions of at least 10 ms with the generic counter (`counter()` in `anvesana-sys`).
- Measure the clock with the add chain on the same core, bracketing each timed repeat, and
  report cycles as ns × that clock.
- Drop repeats whose clock is off the core's median by more than 2 %, and record how many.
- `probe pmu-clock` stays as an optional root-only check of the chain on new hardware.

## Consequences
- Cycle figures without root on Linux and macOS, accurate to the clock's spread.
- Each repeat costs a few extra milliseconds for the clock brackets.
- A new core type needs one root PMU run to confirm the chain is one add per cycle.
