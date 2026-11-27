# ADR-0025: On macOS, run per-core-type tests under QoS classes and label every measurement by the clock measured with it

Status: accepted (pending review in REV-20261126-hzca32); E-core placement amended by ADR-0027
Date: 2026-11-26
Rests on: EXP-20261126-j5790q

## Context
macOS has no thread affinity. QoS classes are hints:
- **User-interactive.** It held P-cores for up to 4 threads, but 79 % of slices at 10 threads.
- **Background.** A spawned background thread ran on P-cores 99.5 % of the time, and on the
  main thread its clock wandered.

Alternatives considered:
- **Trusting the QoS class.** It mislabels results.
- **Asahi Linux on the Mac.** Chips and Cheese did this, but it needs a second OS on the
  machine.
- **Skipping E-cores on macOS.** This loses half the question.

## Decision
- **Placement.** Tests on macOS run in a user-interactive thread for P-cores and a
  background thread for E-cores.
- **Labelling.** Each timed repeat is bracketed by short add-chain clock measurements. A
  repeat whose clock does not match the intended core type (threshold between the core
  types' measured clocks) is dropped and counted. The record carries the clock per repeat
  and the share dropped.
- **Degraded results.** A result with more than half its repeats dropped is marked degraded.

## Consequences
- P-core results on macOS are usable.
- E-core results may be degraded, and the record says so.
- Tests that need two specific cores (core-to-core latency) cannot be labelled on macOS. They
  are reported as unsupported there.
