---
id: EXP-20261203-hmds0e
type: experiment
schema_version: 1
title: Can nvidia-drm scale the N1X panel so GNOME offers a mirror mode with an external monitor?
project: PRJ-0001
status: active            # planned | active | paused | concluded | abandoned
outcome: null             # null | positive | negative | inconclusive | infra
influenced_by: []
created: 2026-12-03
author: agent:claude
protocols: []
materials: []
tags: [display, nvidia-drm, gnome, mirror]
review: pending
asks: 'Can nvidia-drm scale the N1X panel so GNOME offers a mirror mode with an external monitor? (planned: modetest on eDP-1 first, then a scaling patch)'
found: null
---

## Question
GNOME cannot mirror curiosity's panel onto an external monitor: Settings greys out Apply with
"hardware limitation" ([[AGS-20261203-haxjeb]]). The panel (eDP-1) offers only its native
3840x2400 and a Dell U3421WE nothing above 3440x1440, so no shared mode. mutter 50.6 adds its
common modes to a connector only when it has a `scaling mode` property
(`meta-output-kms.c:300`, `meta-kms-connector.c:404`), and nvidia-drm 615.78.08 attaches none:
it has no scaling or viewport code at all. NVKMS can scale a layer (`nvkms-kapi.c`: main layer
`sizeIn`/`sizeOut`, `viewPortIn`), so the gap may be only in nvidia-drm. Can the GB20B's
display engine scale onto the panel, and can a patch to nvidia-drm expose that so mutter offers
the common modes and GNOME mirrors?

## Hypothesis and predictions
- H1: the display engine scales the main layer onto eDP-1. An atomic commit at the native
  3840x2400 mode with a 1920x1200 framebuffer (plane src 1920x1200, CRTC rect 3840x2400) shows
  the pattern filling the panel. If false, the atomic check returns EINVAL or the image shows
  unscaled in a corner, and no driver patch can give GNOME a mirror mode.
- H2: NVKMS accepts a head whose `viewPortIn` is smaller than the native raster on eDP (the
  mechanism NVIDIA's X driver uses for ViewPortIn). A patched nvidia-drm that attaches
  `scaling mode` to the internal connector and drives a non-native mode as native timings
  plus `viewPortIn` makes mutter list its common modes on eDP-1 (`gdctl show --modes`). If
  false, the modeset fails or the panel loses sync at any mode but 3840x2400.
- H3: with H2's patch, Settings offers Mirror at a shared mode (1920x1080 or 2560x1440 are
  in both lists) and both screens show the same picture, while the native mode keeps HDR,
  VRR and 120 Hz and suspend still resumes. If false, mirror is offered but breaks one of
  these, and the patch is not worth carrying.

## Plan
1. RUN (no driver change): H1 from a text VT with GNOME logged out, so nothing else holds DRM
   master: libdrm's `modetest` on eDP-1 at 3840x2400 with a 1920x1200 and a 3440x1440
   plane scaled to the full panel, then centred unscaled for comparison; photographs of the
   panel and modetest's output are the record. Needs the author at the machine.
2. If H1 holds: read nvidia-drm's mode validation and head setup (`nvidia-drm-connector.c`,
   `nvidia-drm-crtc.c`, `nvkms-kapi.c` around the head's mode and viewport) and write a patch
   beside `nix/patches/nvidia-open-*.patch`: `scaling mode` on internal connectors, and the
   non-native mode driven as native timings with `viewPortIn` set to it. Applied through
   `nix/n1x.nix` like the NVPCF read-size fix; the stock module stays the default until RUN 3.
3. RUN: boot the patched module; `gdctl show --modes` on eDP-1; Mirror in Settings with the
   Dell (and the HDMI monitor at the office); native mode HDR, VRR and 120 Hz; one suspend
   and resume; `journalctl -k` for nvidia-drm or NVKMS errors.
4. Either way, report to NVIDIA/open-gpu-kernel-modules: no `scaling mode` on eDP, and the
   USB-C DP connectors reported as `NVKMS_CONNECTOR_TYPE_UNKNOWN` (DRM type Unknown, which
   mutter shows as None-<n>).

Revised after RUN 1 (2026-12-09; written here 2026-12-22): [[RUN-20261203-j6natm]] shows NVKMS
refusing every scaled plane. That rules out the windows' scalers, not H2: the patch would use
the head's viewport scaler, which nvidia-drm does not expose and modetest cannot reach. So
H1's "no driver patch can give GNOME a mirror mode" was too strong, and step 2 stands. Parked
by Ank on 2026-12-09.

## Success criteria
- H1 decided by RUN 1, with modetest's output and a photo of each case.
- Positive: with the patched module, GNOME Settings applies Mirror between the panel and the
  Dell, both show the desktop, the native mode keeps HDR/VRR/120 Hz, and suspend resumes.
- Negative (H1 false, or H2 needs NVKMS changes beyond nvidia-drm): stop, keep the
  user-space mirror window, and report upstream.

## Runs
Listed from each run's `asks:` and `found:` (ADR-0056); metric runs also land in
results.tsv.

## Conclusion
Written when status becomes `concluded`; an agent's draft waits for a human to approve it.
