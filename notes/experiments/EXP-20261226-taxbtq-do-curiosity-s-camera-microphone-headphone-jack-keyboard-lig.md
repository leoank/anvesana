---
id: EXP-20261226-taxbtq
type: experiment
schema_version: 1
title: Do curiosity's camera, microphone, headphone jack, keyboard light, HDMI and tablet mode work in daily use?
asks: Do curiosity's camera, microphone, headphone jack, keyboard light, HDMI and tablet mode work in daily use?                # what it asks; with found:, its line in lists
found: null               # what came of it, written when it is concluded
project: PRJ-0001
status: active           # planned | active | paused | concluded | abandoned
outcome: null             # null | positive | negative | inconclusive | infra
influenced_by: []
created: 2026-12-26
author: agent:claude
protocols: []
materials: []
tags: [hardware, curiosity]
review: pending
---

## Question
Linux detects all of these parts, but no test of them in use is recorded (*Hardware check* of
[[PHS-20261222-ffbyee]]). Which work, and what is wrong with those that do not?

## Hypothesis and predictions
- H1: the camera, the microphones, the headphone jack, the keyboard light and HDMI work as they are.
- H2: tablet mode works before a sleep and after one. If false after one only, `n1x-tablet-mode` or the
  sensor hub does not come back from suspend.

## Plan
1. [[RUN-20261226-taxddh]]: a script goes through the parts and asks what Ank sees and hears.
2. Each part that fails gets its own item in the phase.

## Success criteria
A recorded yes or no for every part; it does not need every part to work.

## Runs
Listed from each run's `asks:` and `found:`; metric runs also land in
results.tsv. Notes on the runs as a whole go here.

## Conclusion
Written when status becomes `concluded`; an agent's draft waits for a human to approve it.
