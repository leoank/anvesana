---
id: PHS-20261118-eazdx1
type: phase
schema_version: 1
title: Phase 4 Close the gap list
project: PRJ-0001
status: active
since: null               # the commit it started at: yajna phase start
until: null               # the commit it finished at: yajna phase done
created: 2026-11-18
author: agent:claude
tags: []
---

## Goal

Drivers, firmware and quirks for each GAP / MISSING, controllers before the devices behind them, up to NixOS as the daily driver on bbaum-pc-7 (`nixosModules.n1x`, `n1x-desktop`). Checked by `inventory compare` exiting 0 for the SoC blocks.

## Progress
One item per piece of work, ticked when it lands; add items as the plan grows and keep the
done ones. The project page's *Progress* lists this phase on one line.
- [ ] Gap list `compare bbaum-pc-7@windows bbaum-pc-7@linux`, SoC controllers first (phase 4)
- [x] nvidia-drm display with the ProArt fixes, and N1X hardware support as `nixosModules.n1x` (ADR-0017)
- [x] Sensor hub on Linux: accelerometers, light and orientation through iio-sensor-proxy ([[EXP-20261113-0c42xp]])
- [x] Tablet mode from the hinge angle: a SW_TABLET_MODE bridge for GNOME ([[EXP-20261117-sm6c0e]]; `n1x-tablet-mode` in n1x-desktop, running on the installed system)
- [x] NixOS installed next to Windows on bbaum-pc-7, 2026-12-02 (neusis ADR-0024 and docs/curiosity-install.md: btrfs on LUKS2 with TPM unlock, systemd-boot on the shared ESP)
- [ ] Installed NixOS as the daily driver on bbaum-pc-7: audio, keyboard backlight (Fn + F8), Wi-Fi, suspend; the ProArt audio and keyboard parts are ASUS-specific (2026-12-03: Wi-Fi connected; 9 s2idle suspend/resume cycles in the journal on 615.78.08; audio and Fn + F8 not checked)
- [x] USB-C external monitor (Dell U3421WE): the DP link works; n1x-display-power no longer turns it off (0813808); mirroring as the `n1x-mirror` portal viewer ([[EXP-20261203-hq07fn]])
- [ ] GNOME's own mirror mode with an external monitor: scaling in nvidia-drm ([[EXP-20261203-hmds0e]])

## Notes
Migrated from PRJ-0001's Progress by `yajna phase migrate`.
