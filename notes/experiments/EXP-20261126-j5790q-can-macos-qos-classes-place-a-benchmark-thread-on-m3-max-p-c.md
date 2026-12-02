---
id: EXP-20261126-j5790q
type: experiment
schema_version: 1
title: Can macOS QoS classes place a benchmark thread on M3 Max P-cores or E-cores reliably enough to characterise each core type?
project: PRJ-0001
status: concluded
outcome: negative
influenced_by: []
created: 2026-11-26
author: agent:claude-anvesana-cpu-microarchitecture
protocols: []
materials: []
tags: [phase-8, cpu, macos, heterogeneous]
review: pending
---

## Question
macOS has no thread-affinity call; Chips and Cheese ran their M1 core-to-core test under Asahi
Linux for that reason. `pthread_set_qos_class_self_np` only hints. Does
`QOS_CLASS_USER_INTERACTIVE` keep a busy benchmark thread on rogue's P-cores, and
`QOS_CLASS_BACKGROUND` on its E-cores, for the whole of a measurement?

## Hypothesis and predictions
H1: background threads are confined to the E-cluster; user-interactive threads stay on P-cores
on an idle machine. We expect every 10 ms slice of a background add chain at about 2.75 GHz,
and at least 95 % of user-interactive slices at about 4.05 GHz with one thread, falling as
more threads than P-cores run. If false, slices are labelled after the fact by their measured
clock and mislabelled slices are dropped, and the per-core-type results say so.

## Plan
1. Probe `qos`: for each QoS class, 30 s of add chain in 10 ms slices, the clock of each slice
   (from [[EXP-20261126-j579d9]]'s add chain) recorded.
2. The same with 1, 4, 10 and 14 concurrent threads per class.
3. Repeat with the machine on battery and on AC.

## Success criteria
A placement rule per core type with at least 95 % of slices on the intended type, or a
per-slice classification that the suite uses instead, recorded as an ADR.

## Runs
One line per run after its link, what was tried and what it showed; `yajna validate`
rejects a bare link here. Metric runs also land in results.tsv.
- [[RUN-20261126-jd1zj3]] A single spawned background thread ran on P-cores 99.5 % of the time; user-interactive holds P-cores up to 4 threads, 79 % at 10

## Conclusion
Draft by agent:claude-anvesana-cpu-microarchitecture, for the author to approve.

H1 is false. QoS classes do not place a thread reliably enough to call a result a P-core or
E-core result:
- A single spawned background thread ran at P-core speeds in 99.5 % of its slices
  ([[RUN-20261126-jd1zj3]]), so background is not confined to E-cores on an idle machine on AC.
- Background set on the main thread gave 1.1 GHz with 26 % spread ([[RUN-20261126-jd1ywq]]),
  and every background latency and ROB sweep was unusable ([[RUN-20261126-jd20ad]],
  [[RUN-20261126-jm8qfp]], [[RUN-20261126-jd20dh]]).
- User-interactive holds P-cores for up to 4 threads (98-99.7 %), 79 % at 10 and 44 % at 14.

For the project:
- On macOS, single-threaded P-core tests run in a user-interactive thread.
- Every measurement is labelled by a clock taken in the same slice, and slices whose clock
  says the wrong core type are dropped (ADR-0025).
- E-core characterisation on macOS is degraded, and [[EXP-20261126-j57bak]] reports it as such.

Not done: the battery repeat.
