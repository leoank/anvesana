---
id: AGS-20261203-qecrmh
type: agent_session
schema_version: 1
title: "suspend drains the battery like awake idle: measure where the power goes"
model: claude-opus-5-5
harness: claude-code
session_id: 52c7d500-9084-4ea7-8194-408668ce534a
host: curiosity
started: 2026-12-03T21:20+00:00
finished: null
created_entities: [EXP-20261203-qedsce, RUN-20261203-qethzp]
edited_entities: []
outcome: pending          # done | failed | aborted | pending
created: 2026-12-03
author: agent:claude
---

## Task

Ank suspended curiosity with the power button, carried it in a bag for 3 h and found it hot:
find what is wrong with suspend, before the nvidia-drm scaling patch
([[EXP-20261203-hmds0e]]).

## What happened

Suspend works mechanically (s2idle, 12 successes, no failures); the problem is its power.
upower's history on the battery: 72 % -> 29 % in 2 h 36 min asleep, ~16 W, against ~11 W awake
and idle. The two wakes during the evening were ACPI events (IRQ 70, lid / power button),
re-suspended by the lid. Suspects: the GPU (`EnableS0ixPowerManagement: 0`), and the SoC,
which ACPI gives only core-level idle states. The ACPI time-and-alarm device (rtc1,
`ACPI000E`) can wake on battery, so I planned timed suspends measured by the charge counter:
[[EXP-20261203-qedsce]], baseline [[RUN-20261203-qethzp]] for Ank to run.
