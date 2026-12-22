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
finished: 2026-12-09T21:36+00:00
created_entities: [EXP-20261203-qedsce, RUN-20261203-qethzp, RUN-20261203-r4y7tj, RUN-20261203-s98261, RUN-20261203-t2x1yw, RUN-20261204-3fm6df, RUN-20261207-jbm6zx, RUN-20261207-mp9ez2]
edited_entities: [EXP-20261203-qedsce]
outcome: done             # done | failed | aborted | pending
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

Baseline [[RUN-20261203-qethzp]]: 15.8 W asleep against 12.2 W awake. S0ix arm
[[RUN-20261203-r4y7tj]] (a one-off `nvidia-s0ix` boot entry in neusis, since removed): 18.7 W,
no gain. Reading NVIDIA's Ubuntu kernel delta corrected my first account: the firmware's
cluster and system idle states exist as power domains under PSCI OS-initiated mode; whether
s2idle reaches them is what [[RUN-20261203-s98261]] reads. Housekeeping on Ank's request:
the neusis entry removed (it was never committed); `n1x-pen` no longer touches the
SPARKDATA automount when the drive is absent (its 90-s hang had made a suspend fail to
freeze).

Probe [[RUN-20261203-s98261]]: 7.2 W awake with the screen blanked, so s2idle adds 9-11 W,
although it does reach the system power domain's state. The stage test
[[RUN-20261203-t2x1yw]] measured nothing. The counter was stalled near full, and the 180-s
holds tripped systemd's 3-min service watchdogs. logind's restart brought up a greeter
session, whose old `n1x-pen` hung on the automount. Rerun written as [[RUN-20261204-3fm6df, RUN-20261207-jbm6zx, RUN-20261207-mp9ez2]]:
service watchdogs off for the run (my call: the alternative was holds under ~45 s), 90-s
holds in two rounds, and a busy-CPU control.

Rerun [[RUN-20261204-3fm6df]] (2026-12-07, after comin deployed the n1x-pen fix): freezer
6.8 W, devices 9.9 W, platform 6.2 W, awake 7.4 W, real s2idle 15.5 W. The drivers and the
LPS0 calls are cleared; in s2idle the machine sits in the system domain's state ~0.51 s at
a time. The busy-CPU control was a mistake (arm64's mdelay does not burn a core). Next,
[[RUN-20261207-jbm6zx, RUN-20261207-mp9ez2]]: s2idle with the core-off state LPI-1 disabled, which keeps the
firmware's cluster, package and system states out.

[[RUN-20261207-jbm6zx, RUN-20261207-mp9ez2]]: s2idle 13.2 W with the deep idle states, 7.2 W with LPI-1 disabled
on every CPU. The firmware's hierarchy, most likely its system state, costs ~6 W in s2idle;
without it, the DC timer does not wake the machine.

Reading NVIDIA's delta for what the firmware expects (Ank chose this over a stopgap or a
kernel rebuild): the system state's _LPI latency and residency are 0xFFFFFFFF us, and the
delta's genpd has a writable debugfs `state_disable` that s2idle honours, so the system
state can be kept out at runtime. Test written as [[RUN-20261207-mp9ez2]].

[[RUN-20261207-mp9ez2]] (2026-12-09): s2idle 15.4 W as usual, 6.6 W with the system state
disabled, 6.1 W with system and package disabled. The firmware's system state is the ~9-W
cost; disabling it at boot is a mitigation that needs Ank's decision (it loses the
time-and-alarm wake).

Ank asked for the boot service: `n1x.s2idleSystemState` (default false) in nix/n1x.nix, a
oneshot `n1x-s2idle-no-system-state` at boot and before every sleep that writes "0 1" to the
system domain's `state_disable` and reads it back, failing when the file is missing (a kernel
without NVIDIA's genpd changes). Before sleep too, because NVIDIA's processor_idle can
rebuild its LPI domains after boot (it reuses existing ones, but a reset would go unseen).
docs/n1x-linux.md updated.
