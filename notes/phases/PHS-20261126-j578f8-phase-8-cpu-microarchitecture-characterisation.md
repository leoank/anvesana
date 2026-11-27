---
id: PHS-20261126-j578f8
type: phase
schema_version: 1
title: Phase 8 CPU microarchitecture characterisation
project: PRJ-0001
status: planned           # planned | active | done | abandoned
since: null               # the commit it started at: yajna phase start
until: null               # the commit it finished at: yajna phase done
created: 2026-11-26
author: agent:claude-anvesana-cpu-microarchitecture
tags: [cpu, microarchitecture, chips-and-cheese]
---

## Goal
Chips and Cheese-depth characterisation of every machine's CPU, per core type and cluster:
memory latency and bandwidth curves, core-to-core latency, out-of-order structure sizes,
frontend and branch prediction, instruction throughput and latency. Results are
characterisation records (ADR-0020) with reports. Checked by curiosity reproducing the
published GB10, X925 and A725 figures, and rogue characterised per core type.

## Progress
One item per piece of work, ticked when it lands; add items as the plan grows and keep the
done ones. The project page's *Progress* lists this phase on one line.
- [x] Timer and clock normalisation ([[EXP-20261126-j579d9]]; ADR-0026)
- [x] Core placement on macOS ([[EXP-20261126-j5790q]]; ADR-0025)
- [x] Latency kernel form and page handling ([[EXP-20261126-j579v6]]; ADR-0023)
- [x] Code generation for structure-size tests ([[EXP-20261126-j57a97]]; ADR-0024)
- [x] Topology: core types, clusters, caches (Linux sysfs, macOS sysctl)
- [x] Memory latency sweep (`characterise latency`, `latency-base-pages`; curiosity [[RUN-20261127-1ddvet]])
- [x] Memory bandwidth sweep: read, write, copy; private and shared; 1 to N threads (`bandwidth`, `bandwidth-mt` v3, `loaded-latency`)
- [x] Core-to-core latency matrix (`characterise c2c` v2; [[EXP-20261126-j57bkq]])
- [x] Out-of-order structure sizes: ROB, register files, schedulers, load and store queues (`characterise ooo` v3; curiosity in [[EXP-20261126-j57bhy]])
- [ ] Frontend: instruction bandwidth against footprint, BTB, direction predictor, return stack (done: `fetch`, `btb`, `direction`; open: a return-stack test with varying return targets)
- [x] Instruction throughput and latency table (`characterise instructions`; [[EXP-20261127-j6k89f]])
- [x] TLB and store-to-load forwarding (`characterise tlb` v2, `characterise forwarding`)
- [x] Characterisation records, `anvesana characterise`, HTML report (docs/library.md)
- [x] curiosity characterised ([[EXP-20261126-j57awm]], [[EXP-20261126-j57bkq]], [[EXP-20261126-j57bhy]])
- [x] rogue characterised ([[EXP-20261126-j57bak]]; E-cores partial, ADR-0027)

## Notes
Methods follow Chips and Cheese (github.com/clamchowder/Microbenchmarks, Apache-2.0) and
Henry Wong's articles; anvesana reimplements them (ADR-0021).
