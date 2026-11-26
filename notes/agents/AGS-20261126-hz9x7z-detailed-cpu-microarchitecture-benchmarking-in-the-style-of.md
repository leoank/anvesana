---
id: AGS-20261126-hz9x7z
type: agent_session
schema_version: 1
title: Detailed CPU microarchitecture benchmarking in the style of Chips and Cheese, as a reusable library
model: "claude-opus-5-5"
harness: "claude-code"
started: 2026-11-26T16:21+00:00
finished: null
created_entities: []
edited_entities: []
outcome: pending          # done | failed | aborted | pending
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
