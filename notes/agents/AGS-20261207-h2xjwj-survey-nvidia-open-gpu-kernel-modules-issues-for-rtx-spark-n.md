---
id: AGS-20261207-h2xjwj
type: agent_session
schema_version: 1
title: Survey NVIDIA open-gpu-kernel-modules issues for RTX Spark / N1X fixes relevant to curiosity
model: claude-opus-5-5
harness: claude-code
session_id: 52c7d500-9084-4ea7-8194-408668ce534a
host: curiosity
started: 2026-12-07T15:33+00:00
finished: 2026-12-07T15:33+00:00
created_entities: []
edited_entities: []
outcome: done             # done | failed | aborted | pending
created: 2026-12-07
author: agent:claude
---

## Task

Ank: while the n1x-pen fix deploys, search NVIDIA/open-gpu-kernel-modules issues for RTX
Spark / N1X reports and whether the community has fixes for curiosity's open problems
(s2idle power, [[EXP-20261203-qedsce]]; nvidia-drm scaling, [[EXP-20261203-hmds0e]]).

## What happened

Searched with GitHub's public search API (`gh` is not logged in) on N1X, RTX Spark, GB20B,
GB10, DGX Spark, s2idle, S0ix, battery drain, laptop models, plane/nvidia-drm scaling.

- No issue reports s2idle power or drain on N1X: our 16-19 W suspend is unreported there.
- #1577 (closed): 620.73.04 refuses suspend on N1X (GB20B listed PM-unsupported, 0x56);
  fixed in 620.85.02. Curiosity runs 615.78.08, unaffected. A Dell XPS 16 reporter got one
  good cycle with both s2idle and `deep` on a patched 620.73.04.
- #1361/#1593/#1553: "Flip event timeout" (3 s per head) on suspend entry, DPMS wake and
  logout, regressed in 615.71.09/620.70.06, still present in 620.85.02, no NVIDIA reply;
  an N1X eDP report on 620.73.04 says DPMS wake hits it every time and s2idle resume
  sometimes leaves a black screen. Curiosity's kernel log has none in 7 days.
- #1521 (GPU clock floor on AC; Ank's NVPCF buffer patch is cited there): new
  workarounds, SPBM PL1/PL2 pokes (Lenovo) and HP BIOS F.07 fixing idle GPU power.
- #1458 Surface Laptop Ultra carveout; #1582 pageable memcpy; #1510/#1511 primary plane
  SRC_X/Y offset (black), the closest to the scaling work but not about scaling.
