---
id: EXP-20261230-shvtg8
type: experiment
schema_version: 1
title: Why does curiosity idle at about 9 W at times and about 14 W at others on battery?
asks: Why does curiosity idle at about 9 W at times and about 14 W at others on battery?                # what it asks; with found:, its line in lists
found: null               # what came of it, written when it is concluded
project: PRJ-0001
status: active           # planned | active | paused | concluded | abandoned
outcome: null             # null | positive | negative | inconclusive | infra
review: pending
influenced_by: [EXP-20261230-s6j9t6]
created: 2026-12-30
author: agent:claude
protocols: []
materials: []
tags: [phase-10, power]
---

## Question

[[RUN-20261230-s8jkg9]] read 15.5 W from a desktop left alone, where the evening before gave about 9 W. The battery's history
shows both levels on 29 and 30 December. Why?

Read from the metrics on ghost001 (one sample a minute, 21 to 30 December) before any test:
- **The 14-15 W of the mornings of 29 and 30 December was not idle**: the GPU was about 10 % busy at 690 MHz and the CPU
  about 5 %, for up to an hour at a time, against 0 % and 1-2 % at the 9-10 W level. Something on the screen kept drawing;
  the metrics do not say which program.
- **The evening of 30 December is something else**: CPU and GPU as quiet as at the low level, yet 16 W.
- Quiet minutes (CPU under 2.5 %, GPU at most 1 %): mostly 11-12 W to 27 December 01:59, about 7 to 10 W later that day,
  9-10 W from 29 December to the morning of 30 December, 16 W that evening. The keyboard light was dead from
  28 December 17:19 to 30 December, and white on all keys that evening.

## Hypothesis and predictions
- H1: the keyboard light. If true, switching it off takes several watts off, twice over.
- H2: what the OLED panel shows. If true, a white screen draws several watts more than a black one.
- H3: the Keyball keeps its USB controller awake. If true, unplugging it takes off a watt or more.
- H4: something left on by the five short sleeps of that evening. If none of the others explains 16 W, a restart brings it
  back to about 9 W.

## Plan
1. [[RUN-20261230-shvvxt]]: the first three, one at a time, Ank switching.
   H1 holds: 5.5 W, nearly all of that evening's excess. H3 is about 0.5 W, under the 1 W predicted. H2 was not tested:
   the terminal did not change colour. H4 is not needed.
   Added: [[RUN-20270101-q2tnzf]], the light at 100 to 0 % of white, to choose what it does on battery.
2. If they do not add up to about 6 W: the same reading after a restart.
3. The busy level: which program draws while the desktop looks still.

## Success criteria
The 6 W of that evening accounted for to within 1 W, and the program behind the busy level named.

## Runs
Listed from each run's `asks:` and `found:`; metric runs also land in
results.tsv. Notes on the runs as a whole go here.

## Conclusion
Written when status becomes `concluded`; an agent's draft waits for a human to approve it.
