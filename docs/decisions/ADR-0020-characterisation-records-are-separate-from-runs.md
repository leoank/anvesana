# ADR-0020: CPU characterisation results are records of their own, separate from benchmark runs

Status: accepted
Date: 2026-11-26

## Context
A benchmark run (`run.json`) holds scalar metrics that `health` compares with a baseline
every month. Characterisation produces curves (latency against size), matrices (core to
core) and step-detected structure sizes, measured rarely: when a machine arrives, after
firmware or kernel changes, or for a question. Inventory snapshots made the same split for
the same reason (ADR-0001).

Alternative considered: each characterisation as a suite benchmark whose points become
hundreds of metrics in `run.json`. Health, history and compare would then treat every curve
point as a regression candidate, and the runner's one-process-per-benchmark model with a
`--duration` does not fit sweeps that take as long as they need.

## Decision
`anvesana characterise <test>…` writes a characterisation record under
`<store>/<machine>/characterise/<machine>_<YYYY-MM-DD_HHMMSS>_<os>/`: `characterise.json`
(schema 1: machine, environment, topology, per test its method `VERSION`, parameters,
core placement and the data as series or matrices) and an HTML report rendered from it.
Each test may name a few headline scalars (L1 and DRAM latency, the median core-to-core
latency); a run may copy those into `run.json` as ordinary metrics for health checks.

## Consequences
- Curves are compared by `characterise compare`, not by `health`.
- Records follow ADR-0004 (no serials or user names) and ADR-0010 (BIOS and system identity).
