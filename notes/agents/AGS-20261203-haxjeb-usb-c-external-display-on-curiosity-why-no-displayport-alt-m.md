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
created_entities: []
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

