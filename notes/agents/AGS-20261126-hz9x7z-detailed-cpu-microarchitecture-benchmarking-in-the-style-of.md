---
id: AGS-20261126-hz9x7z
type: agent_session
schema_version: 1
title: Detailed CPU microarchitecture benchmarking in the style of Chips and Cheese, as a reusable library
model: "claude-opus-5-5"
harness: "claude-code"
started: 2026-11-26T16:21+00:00
finished: 2026-11-26T17:04+00:00
created_entities: [PHS-20261126-j578z8, PHS-20261126-j578f8, PHS-20261126-j578qm, EXP-20261126-j579d9, EXP-20261126-j5790q, EXP-20261126-j579v6, EXP-20261126-j57a97, EXP-20261126-j57awm, EXP-20261126-j57bkq, EXP-20261126-j57bhy, EXP-20261126-j57bak, RUN-20261126-jd1xjn, RUN-20261126-jd1ywq, RUN-20261126-jd1ygf, RUN-20261126-jd1zj3, RUN-20261126-jd1z33, RUN-20261126-jd20ad, RUN-20261126-jd20va, RUN-20261126-jd20dh, RUN-20261126-jm8p7b, RUN-20261126-jm8qfp, REV-20261126-hzca32]
edited_entities: [PRJ-0001]
outcome: done             # done | failed | aborted | pending
created: 2026-11-26
author: agent:claude-anvesana-cpu-microarchitecture
---

## Task
Build detailed CPU characterisation for the fleet, modelled on Chips and Cheese's deep dives
(memory hierarchy latency and bandwidth, core-to-core latency, out-of-order structure sizes,
branch prediction, execution throughput), written so anvesana can be imported as a library by
other projects. Every design question that rests on unchecked behaviour gets an experiment first.
Before starting: update the yajna flake input and refresh the skill.

## What happened
- neusis's `yajna` input was already at github:leoank/yajna b37b3c9 (0.46.0); `nix flake update
  yajna` changed nothing. rogue's profile still has 0.41.0 until `darwin-rebuild switch`, so this
  session runs the 0.46.0 build from neusis's lock. `yajna skill` refreshed the skill on main
  (uncommitted) and on this branch.
- Branch `anvesana/cpu-microarchitecture` made with `yajna worktree PRJ-0001`.
- The author chose (interview, two rounds): Rust core with PyO3; a Cargo workspace of six
  crates with an incremental port from Python; characterisation records separate from runs;
  all four measurement groups; monitoring grown from `hw/monitor.py` and fitting a Grafana
  stack. Recorded as ADR-0019 to 0022 (0022 proposed; neusis runs no metrics stack yet).
- Chips and Cheese's methods read from ten articles and github.com/clamchowder/Microbenchmarks
  (Apache-2.0) by a research subagent; their GB10/X925/A725 figures became the predictions.
- Decided without asking: Nix packaging with `rustPlatform` and an overlay, the probe CLI, the
  run scripts, and committing on this branch (asked: yes).
- Surprises: the correlation prefetcher on X925/A725 (fixed by the long chain pattern);
  macOS background QoS running on P-cores; the M3 Max P-core sustaining 3.61 GHz, not 4.05;
  build-time code generation far cheaper than predicted.
- Left for the author: the root PMU run [[RUN-20261126-jd1ygf]], approving the three draft
  conclusions and ADR-0023 to 0025 in [[REV-20261126-hzca32]], and `darwin-rebuild switch` on
  rogue for yajna 0.46.0. Bandwidth and core-to-core modules are written but not yet run.

