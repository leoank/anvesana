---
id: EXP-20261230-s6j9t6
type: experiment
schema_version: 1
title: Which mode does GNOME start curiosity's panel in, and can it be 60 or 120 Hz with variable refresh from the start?
asks: Which mode does GNOME start curiosity's panel in, and can it be 60 or 120 Hz with variable refresh from the start?                # what it asks; with found:, its line in lists
found: "in 120 Hz, fixed; with 60 Hz, variable refresh and HDR stored for the panel alone it starts, logs in and wakes in that mode"               # what came of it, written when it is concluded
project: PRJ-0001
status: concluded           # planned | active | paused | concluded | abandoned
outcome: positive             # null | positive | negative | inconclusive | infra
review: pending
influenced_by: []
created: 2026-12-30
author: agent:claude
protocols: []
materials: []
tags: [phase-10, display]
---

## Question

After a wake, at the login screen and after the login, curiosity's panel comes on, goes dark and comes back (Ank,
2026-12-30). The journal has n1x-display-power changing the mode at each of those moments, 1-2 s after the picture. Can GNOME
start in the wanted mode instead?

From mutter 51.1's source (`meta_monitor_manager_ensure_configured`, `meta-monitor-config-store.c`): it applies a stored
configuration for the exact set of monitors, else the current or previous one, else the panel's default, 120 Hz fixed.
`~/.config/monitors.xml` has none for the panel alone, only with an external monitor. A stored one can say
`<ratemode>variable</ratemode>` and `<colormode>bt2100</colormode>`. A `monitors.xml` in the system's configuration
directories is read too, before the user's.

## Hypothesis and predictions
- H1: a change between two variable-refresh modes, 60 and 120 Hz, does not darken the panel; one between fixed and
  variable does. If true, one stored mode does for the charger and the battery both. If false, the stored mode has to be
  the one for battery, and a wake or a login on the charger still switches once.
- H2: with that mode stored for the panel alone, GNOME starts and wakes in it, and n1x-display-power changes nothing at
  that moment.
- H3: a system-wide file does the same for the login screen.

## Plan
1. [[RUN-20261230-s6jajb]]: eight mode changes, Ank watching. Answers H1.
   H1 is false, and the other way round: 60 to 120 Hz darkens it even with variable refresh on both sides, fixed to
   variable at 120 Hz does not, and HDR on or off does.
2. [[RUN-20261230-s8jkg9]], added after that: what 60 Hz saves on battery, which was never measured. If it is under
   0.3 W (about 3 % of an idle desktop's 9 W), 120 Hz stays on battery too and no change of rate is left anywhere; else
   the stored mode is 60 Hz, and a wake or login on the charger, and the charger itself, still darken it once.
   It is 1.56 W, so 60 Hz stays and is the mode to store.
3. [[RUN-20261230-shvs3m]]: the stored mode in Ank's `monitors.xml`, kept aside first: log out and in, then a sleep by the lid. Answers H2.
   H2 holds.
4. [[RUN-20270101-q2v0xv]]: the same as `/etc/xdg/monitors.xml` from `nixosModules.n1x-desktop`, and a restart. Answers H3.

## Success criteria
No dark moment after the picture first comes on: at the login screen, after the login and on a wake, on battery at least.

## Runs
Listed from each run's `asks:` and `found:`; metric runs also land in
results.tsv. Notes on the runs as a whole go here.

## Conclusion
Draft, for Ank to approve.

With nothing stored for the panel alone GNOME starts it at 120 Hz fixed, and n1x-display-power changed that a second or two
later. It is going between 60 and 120 Hz, or switching HDR, that darkens the panel; variable refresh on or off does not
([[RUN-20261230-s6jajb]], H1 false). 60 Hz saves 1.56 W on battery ([[RUN-20261230-s8jkg9]]), so that is the mode to store.

Stored in Ank's own `monitors.xml`, GNOME logged in and woke in it and Ank saw no dark moment ([[RUN-20261230-shvs3m]], H2).
Stored in `/etc/xdg/monitors.xml`, from `nixosModules.n1x-desktop` and live on curiosity, the login screen starts in it too
([[RUN-20270101-q2v0xv]], H3, from the journal only).

Left as it is: on the charger the screen still goes dark once at each of those moments, and when the charger goes in or
out, because the rate goes to 120 Hz.
