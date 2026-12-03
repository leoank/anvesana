---
id: AGS-20261203-haxjeb
type: agent_session
schema_version: 1
title: "USB-C external display on curiosity: why no DisplayPort alt mode registers (ucsi GET_CURRENT_CAM failed)"
model: "claude-opus-5-5"
harness: claude-code
session_id: 52c7d500-9084-4ea7-8194-408668ce534a
host: curiosity
started: 2026-12-03T15:47+00:00
finished: null
created_entities: [EXP-20261203-hmds0e, EXP-20261203-hq07fn, RUN-20261203-hq07zd, RUN-20261203-j6natm]
edited_entities: []
outcome: pending          # done | failed | aborted | pending
created: 2026-12-03
author: agent:claude
---

## Task
The author asked to focus on the USB-C external display on curiosity (installed NixOS): a USB-C monitor shows nothing, ucsi_acpi logs `GET_CURRENT_CAM command failed` and no DisplayPort alt mode registers on either port (notes/tasks.md). Find why, and what Linux needs for DP alt mode on the N1X.

## What happened
- No monitor at the start; the port0 partner was the PD charger, and `GET_CURRENT_CAM command failed` also logs when the charger is plugged, so it is not about displays. Neither port lists alt modes of its own; `typec_displayport` never loads.
- 15:47 the author plugged a Dell U3421WE (USB-C, with a Microchip USB5906 hub and RTL8153 Ethernet) into port1: it lit and went dark. DRM `card1-Unknown-3` connected, disabled; mutter lists it as `None-3` in no logical monitor. One second after the plug `n1x-display-power` logged `eDP-1: … -> 3840x2400@120.000+vrr`: its monitor count matched only `eDP|DP|HDMI|DVI|VGA-<n>`, so it saw eDP-1 alone and its `gdctl set` of eDP-1 alone turned the Dell off.
- So the DisplayPort path over USB-C works: the firmware/EC enters DP alt mode, and the UCSI error and missing port alt modes do not stop it.
- Fix (decided without asking, a mechanical bug): count every `Monitor <name> (` line of `gdctl show`; on the live output it gives eDP-1 and None-3 where the old match gave eDP-1. `rtx-spark-desktop` evaluates. Stopped the user unit `n1x-display-power` for this session so the Dell can be enabled before the rebuild.
- Committed the fix as 0813808 at the author's word; the author confirmed the Dell works when enabled.
- Mirror mode: GNOME Settings greys out Apply with "hardware limitation". eDP-1 offers only 3840x2400; the Dell 720x576 to 3440x1440; no shared resolution. drm_info: eDP-1 has no `scaling mode` property (the Dell's connector is type 0, Unknown, hence mutter's None-3). mutter 50.6 adds common modes only when that property exists (meta-output-kms.c:300, meta-kms-connector.c:404), so GNOME cannot mirror these two on nvidia-drm. Options put to the author rather than chosen.
- Option 1 as asked (wl-mirror) cannot work on GNOME: wl-mirror 0.18.5 captures only through wlr-screencopy, wlr-export-dmabuf or ext-image-copy-capture, and mutter 50.6 advertises none of them (wayland-info: 43 globals, no capture protocol); GNOME captures only through the ScreenCast portal. Asked the author before building a portal-based viewer instead.
- Option 2 planned as [[EXP-20261203-hmds0e]]: nvidia-drm 615.78.08 has no scaling or viewport code and attaches no `scaling mode`, but NVKMS's kapi passes the main layer's sizeIn/sizeOut and viewPortIn (`nvkms-kapi.c` ~3060-3085), so the scaler may be reachable. First run is modetest (nixpkgs libdrm.bin) from a VT with GNOME logged out. The connector type Unknown comes from `nvkms_connector_type_to_drm_connector_type` (`nvidia-drm-utils.c:83`) for NVKMS_CONNECTOR_TYPE_UNKNOWN.
- The author chose a portal viewer for option 1. Planned [[EXP-20261203-hq07fn]] and [[RUN-20261203-hq07zd, RUN-20261203-j6natm]] before testing; wrote `nix/n1x-mirror.py` (ScreenCast portal with persist_mode 2 and a saved restore token, pipewiresrc into gtk4paintablesink, GTK 4 window full-screen on the first non-eDP monitor, `--stats`/`--duration`) and `nix/n1x-mirror.nix`; it builds with the flake's nixpkgs and its wrapper finds pipewiresrc, gtk4paintablesink, videoconvert and queue. Not started against the portal yet: the run needs the author at the machine.
- [[RUN-20261203-hq07zd, RUN-20261203-j6natm]] run by the author and recorded; the author found the picture fine and put the CPU figure down to a build in another session, and asked for good enough rather than perfect. Concluded [[EXP-20261203-hq07fn]] positive as a draft, added `n1x-mirror` with a "Mirror Display" desktop entry to n1x-desktop's packages (builds; rtx-spark-desktop evaluates), ticked the USB-C monitor on phase 4 and added the nvidia-drm mirror item.
- Committed 8a96531 and pushed main (0393ee0..8a96531) at the author's word. Started [[EXP-20261203-hmds0e]]: [[RUN-20261203-j6natm]] runs modetest from a text console (five cases, the author answers each); IDs found from drm_info at run time; script checked statically (syntax, modetest 2.4 option syntax, card lookup, ID parser against today's dump). Waiting for the author at the machine.

