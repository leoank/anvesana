---
id: EXP-20261121-h11gbm
type: experiment
schema_version: 1
title: Can an EQ measured against Windows bring curiosity's speakers on Linux to MSI's tuning?
project: PRJ-0001
status: active            # planned | active | paused | concluded | abandoned
outcome: null             # null | positive | negative | inconclusive | infra
influenced_by: []
created: 2026-11-21
author: agent:claude
review: pending
protocols: []
materials: []
tags: [phase-4, audio, speakers, linux, windows]
---

## Question

Curiosity's two RT1320 speaker amplifiers run on their ROM defaults on Linux; on Windows MSI's
tuning applies (in an obfuscated Realtek container, RTKDAT_1462.dat, not usable on Linux). The
optional "Speakers (DSP)" output (`n1x.speakerDsp`: Bankstown bass, LSP loudness, limiter) was
tuned by ear. How far apart are the two systems' frequency responses, and can a fitted EQ in the
Linux filter-chain close the gap?

## Hypothesis and predictions
H1: MSI's tuning is mostly a static EQ (and level) on top of the same amplifiers. If true, the
Windows-minus-Linux difference is smooth and repeatable, and up to 8 peaking filters within
+-6 dB bring it to within ~2 dB rms between 150 Hz and 16 kHz; if false, the difference is
level-dependent (dynamic processing, bass limiting) or too ragged to fit.

## Plan
1. Blue Yeti USB microphone (cardioid, gain fixed) at the listening position; the same
   position, posture and mic gain on both systems. `scripts/speaker-sweep.py measure`:
   exponential sweeps, deconvolved and 1/6-octave smoothed. The mic's and room's responses
   are in both measurements and cancel in the difference.
2. Linux: the plain speaker sink, and Speakers (DSP).
3. Windows: MSI's tuning as shipped.
4. `speaker-sweep.py compare`: the difference aligned at 500 Hz-2 kHz, peaking filters fitted,
   added to the filter-chain, and measured again on Linux.

## Success criteria

Repeatable measurements (sweep-to-sweep spread under 1 dB, 150 Hz-16 kHz) on both systems, a
fitted EQ in the image, and a Linux re-measurement within ~2 dB rms of Windows over that band.

## Runs
One line per run after its link, what was tried and what it showed; `yajna validate`
rejects a bare link here. Metric runs also land in results.tsv.
- [[RUN-20261121-h15hwf]] compute run, not yet described

## Conclusion
Written once, by a human, when status becomes `concluded`.
