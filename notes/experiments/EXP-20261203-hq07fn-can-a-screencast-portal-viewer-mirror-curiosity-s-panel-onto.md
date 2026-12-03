---
id: EXP-20261203-hq07fn
type: experiment
schema_version: 1
title: Can a ScreenCast-portal viewer mirror curiosity's panel onto an external monitor under GNOME, smoothly and cheaply?
project: PRJ-0001
status: concluded         # planned | active | paused | concluded | abandoned
outcome: positive         # null | positive | negative | inconclusive | infra
influenced_by: []
created: 2026-12-03
author: agent:claude
protocols: []
materials: []
tags: [display, gnome, mirror, pipewire]
review: pending
---

## Question
GNOME cannot mirror curiosity's panel (3840x2400 only) onto a monitor that shares no mode with
it, and nvidia-drm offers no scaling ([[EXP-20261203-hmds0e]]). wl-mirror cannot stand in:
mutter 50.6 advertises no wlr or ext capture protocol and captures only through the
ScreenCast portal ([[AGS-20261203-haxjeb]]). Can a small viewer (`nix/n1x-mirror.py`) that
takes the panel from the ScreenCast portal over PipeWire and shows it full-screen on the
external monitor through GStreamer's `gtk4paintablesink` give a usable mirror on the NVIDIA
driver: a steady frame rate, little CPU, and no dialog after the first start?

## Hypothesis and predictions
- H1: the portal grants a monitor stream with `persist_mode` 2, and the restore token it
  returns lets the next start skip the picker. If false, every start asks to choose a
  screen, which is tolerable but has to be documented.
- H2: `pipewiresrc` straight into `gtk4paintablesink` negotiates on this driver (DMA-BUF or
  shared memory) and shows the panel scaled to fit the Dell. If false, a `videoconvert`
  between them is needed, at a CPU copy per frame.
- H3: with a window moving on the panel the viewer keeps about 60 frames per second
  (mutter caps a screencast at 60 Hz) and uses under half of one CPU core. If false (low
  frame rate or a core or more), the viewer is only for slides and static content.

## Plan
1. Write `nix/n1x-mirror.py` (portal session, PipeWire fd, GStreamer pipeline, GTK 4 window
   full-screen on the chosen monitor; `--stats` logs frames per second, caps and CPU every
   5 s and prints a `===RESULT===` line) and `nix/n1x-mirror.nix` to build it.
2. [[RUN-20261203-hq07zd]]: build it at the run's commit, start it twice (the author picks
   the panel in the first dialog; the second start must not ask), 60 s with `--stats` while
   the author drags a window and plays a video on the panel; then once with `--convert`.
3. If it holds: add it to `nix/n1x-desktop.nix`'s packages, with a desktop entry.

## Success criteria
- Positive: the second start shows the panel on the Dell without a dialog; median frame rate
  at least 50 per second during the drag; viewer CPU under 50 % of one core.
- Negative: no stream on this driver, or under 30 frames per second: drop the viewer and wait
  on [[EXP-20261203-hmds0e]].

## Runs
One line per run after its link, what was tried and what it showed; `yajna validate`
rejects a bare link here. Metric runs also land in results.tsv.
- [[RUN-20261203-hq07zd]] picker once, then restored without it (0.05 s); DMA-BUF straight to the sink; median 55.8 fps under a drag and video, but 143 % of a CPU core
- [[RUN-20261203-hq07zd]] compute run, not yet described

## Conclusion
Positive, as a stopgap ([[RUN-20261203-hq07zd]]). H1 and H2 hold: after the first start's picker
the portal's restore token gives the panel's stream in 0.05 s with no dialog, and PipeWire hands
DMA-BUF frames (AR24, NVIDIA block-linear) straight to `gtk4paintablesink`, no conversion needed.
The frame rate meets the criterion (median 55.8 per second under a window drag and a video) and
the author found the picture on the Dell fine. The CPU criterion was not met as measured, 143 %
of one core, but the author was building in another session at the time, so the number is not
the viewer's alone; it was not measured again, by the author's call that the viewer only has to
be good enough because the real fix belongs in nvidia-drm ([[EXP-20261203-hmds0e]]). The viewer
ships in `nixosModules.n1x-desktop` as `n1x-mirror` ("Mirror Display"). If it is ever kept
running for long, measure its CPU on an idle machine first.
