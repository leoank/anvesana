---
id: PHS-20261222-ffbyee
type: phase
schema_version: 1
title: Phase 10 Daily-driver hardening on curiosity
project: PRJ-0001
status: active
since: 43570e009eb72f7fe6311d4cbf11bbafc2843628
until: null               # the commit it finished at: yajna phase done
commits: [433a267500df222a0d7e290eb99caa6d484ab90f]
created: 2026-12-22
author: agent:claude
tags: []
---

## Goal

Make curiosity on NixOS a laptop Ank can rely on every day: losing or breaking it costs no
work, it can be carried asleep, it can be updated without breaking, and every built-in part
is known to work or known not to. Phase 4 ([[PHS-20261118-eazdx1]]) got the hardware running;
this phase is about trusting it. In order of importance, from the status review of
2026-12-22.

Done when a restore from backup has been tested, suspend's remaining draw has a named cause,
an update has a tested way back, and the hardware checklist has a result on every line.

## Progress
One item per piece of work, ticked when it lands; add items as the plan grows and keep the
done ones. The project page's *Progress* lists this phase on one line.
- [x] Backups 1: encrypted, scheduled backups of what cannot be recreated, off the machine (none existed on 2026-12-22)
- [x] Backups 2: a restore tested from another machine, and an alert when a backup is missed or fails (restore done on rogue, [[RUN-20261226-5fd24p]]; the stale-backup alert reached Ank by email on 2026-12-26, once the shared key had its name)
- [x] Suspend 1: one real overnight suspend on battery with the system state off, its drain read from the monitor's history; conclude [[EXP-20261203-qedsce]] (5.75 W over 7.1 h, [[RUN-20261226-7h3qqg]])
- [ ] Backups 3: the backup and its alert wait for the network after a wake (on 2026-12-26 both ran before it was up: one skipped, the other failed). The wait is deployed and every backup of 2026-12-27 finished; left: one that starts right after a wake
- [x] Suspend 2: Windows' `powercfg /sleepstudy` on this machine: does the firmware's deepest state save power there, and what keeps it out? It does, at 0.29 W over 2.5 h ([[RUN-20261226-sma0sq]]), so the rest is Linux's to fix
- [x] Suspend 3: find what Linux does differently in the deepest state, where Windows draws 0.3 W and Linux 15 W ([[EXP-20261226-sm9r30]]). The SSD's PCIe link had no power states; with them, 0.34 W over a night
- [x] Suspend 4: the fix live on curiosity: rebelfleet takes it in, a restart, then a sleep by the lid checked. Live since 2026-12-27; the first sleep by the lid, 52 minutes, left the battery at 90 % (0.4 W at most), in one unbroken stay. Known cost: Linux cannot write EFI variables after such a sleep until a restart; the cause is not known
- [ ] Suspend 5: every sleep wakes. The sleep by the lid at 06:02 on 2026-12-28 never did: black screen when the lid opened about 11 h later, laptop cool, battery about 49 % before and 46 % after, reset with the power button. The GPU then failed to start (GSP-FMC 0x89b) until a full power-off. Cause not known; two shorter sleeps in the same boot woke. Repeated sleeps to bring it about again: [[EXP-20261228-shz468]]. A second one, 2026-12-29 07:16. Ank's finding: it fails when the power button is pressed while it is waking. With GNOME's action for the button set to "nothing", five of five short sleeps woke with such presses ([[RUN-20261230-rfxfdx]]); to do: that setting in rebelfleet, then a few long sleeps. A third failed wake on 2026-12-31 09:16, with that setting on. All three lasted over 9 h, and every sleep up to 7.4 h woke. Next: a night with a timer's wake every 3 h ([[RUN-20270102-0tw2bx]])
- [x] One screen change per wake: the panel comes on, goes dark and comes back, as GNOME wakes it at its default 120 Hz and n1x-display-power switches it to 60 Hz with variable refresh about 1.2 s later on battery. The same at every boot, on the charger too (120 Hz to 120 Hz VRR): once at the login screen and again 1-2 s after the login (Ank saw it, the journal has it): [[EXP-20261230-s6j9t6]]. Gone on battery since 2027-01-02, with the mode stored in `/etc/xdg/monitors.xml`; on the charger one change to 120 Hz remains
- [ ] Suspend 6: every sleep saves power. The one on 2026-12-30 07:50 took the battery from 80 % to 9 % in 3.7 h, about 20 W, with the SSD's link states on; the next, in the same boot, drew about 0.3 W over 6 h. Over the three sleeps of that boot the chip entered its deepest state 25,946 times, about every half second of the bad one, where a good sleep has one entry: the same pattern as before the fix of Suspend 3. What brought it back is not known: all four bad sleeps so far had the Logitech receiver plugged in, which by itself does no harm, but once its mouse has been used every sleep is bad ([[RUN-20270101-qv8cv1]]); not letting the receiver wake the laptop makes every sleep good ([[RUN-20270101-r5krya]], [[EXP-20261230-rfxeyn]]); that is a udev rule in n1x.nix, live since 2027-01-02, and the receiver reads `disabled`. Left: a long sleep with it
- [x] Keyboard light on battery: on full white it draws 5.5 W, more than half of what the rest of the idle laptop does (10 W) ([[RUN-20261230-shvvxt]]); at 5 %, which is enough to type by, 0.1 W ([[RUN-20270101-q2tnzf]]); have it go to that by itself on battery (n1x-keyboard-light in n1x-desktop, live since 2027-01-02; it ran on battery without an error). It goes full white with the charger (Ank, 2027-01-02). A light that is off stays off until Fn+F8, as the service sets only the colour. Dim white after a sleep too (Ank, 2027-01-02)
- [ ] Keyboard light: dark after the failed wake of 2026-12-28. Its USB controller (1462:1609) did not answer in the three boots after it, and came back with the sleep of 2026-12-29 19:48. The keys light again since 2026-12-30, before anything was sent to it, and it takes commands from Linux. Dark again on 2027-01-01: the controller fails to answer at every start since the first hang, comes back on USB with the first sleep, and then stays dark until Fn+F8 is pressed (Ank, 2027-01-01). Left: why it does not answer at a start
- [x] Updates 1: a way to try a new kernel or NVIDIA driver on curiosity and get back (CI does not build this machine; comin deploys straight to it); works in virtual machines ([[RUN-20261226-hrrwzc]]), and a one-boot trial tried here ([[RUN-20261226-mnpkbb]], [[EXP-20261226-hrrvc1]])
- [ ] Balanced profile: single small SSD reads take 0.54 ms, 0.07 ms on performance ([[EXP-20261227-m3mc8h]]), and large ones, one at a time, 783 MB/s against 2,222 ([[EXP-20261228-pxnjhh]]); find a setting that keeps the SSD fast without costing much battery
- [ ] Updates 2: decide on driver 620 once its flip-timeout regression (open-gpu-kernel-modules #1361) is fixed; 615.78.08 until then
- [x] Security: confirm the TPM + PIN enrolment and an off-machine recovery key; decide on Secure Boot (off today). PIN confirmed on 2026-12-26; the recovery key was tested on 2026-12-27 and opens the disk. Secure Boot stays off (Ank, 2026-12-27): the PIN covers theft; what is accepted is tampering with the boot files by somebody alone with the laptop
- [ ] Hardware check: camera, microphone, headphones, Fn + F8, tablet mode after a resume, HDMI (all detected, no recorded test; also closes phase 4's daily-driver item)
- [x] The login screen's session: pipewire crashes at most boots, gnome-shell once (2026-12-21). Gone since the update of 2026-12-22: PipeWire 1.6.10 fixed its x11-bell module, which crashed when the login screen's X server went away; gnome-shell fell over after it
- [x] docs/n1x-linux.md brought up to date (2026-12-27)

## Notes
Kept in their own phases: the cuBLASLt power budget and keyboard RGB
([[PHS-20261118-eazdzr]]), GNOME's mirror mode (phase 4, [[EXP-20261203-hmds0e]], parked).
Speaker tuning and the VP9 decoder report are in notes/tasks.md.
