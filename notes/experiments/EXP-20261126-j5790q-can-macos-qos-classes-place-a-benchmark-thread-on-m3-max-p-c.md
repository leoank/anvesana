---
id: EXP-20261126-j5790q
type: experiment
schema_version: 1
title: Can macOS QoS classes place a benchmark thread on M3 Max P-cores or E-cores reliably enough to characterise each core type?
project: PRJ-0001
status: planned           # planned | active | paused | concluded | abandoned
outcome: null             # null | positive | negative | inconclusive | infra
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

## Conclusion
Written when status becomes `concluded`; an agent's draft waits for a human to approve it.
