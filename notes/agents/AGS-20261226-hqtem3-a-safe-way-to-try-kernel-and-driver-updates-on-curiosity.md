---
id: AGS-20261226-hqtem3
type: agent_session
schema_version: 1
title: a safe way to try kernel and driver updates on curiosity
model: claude-opus-5-6
harness: claude-code
session_id: 52c7d500-9084-4ea7-8194-408668ce534a
host: curiosity
started: 2026-12-26T16:09+00:00
active: 2026-12-26T17:13+00:00
finished: null
created_entities: [EXP-20261226-hrrvc1, RUN-20261226-hrrwzc]
edited_entities: [PHS-20261222-ffbyee]
outcome: pending          # done | failed | aborted | pending
created: 2026-12-26
author: agent:claude
---

## Task

Ank: go ahead with a safe way to try kernel and driver updates on curiosity, with an easy way back
(*Updates 1* of [[PHS-20261222-ffbyee]]).

## What happened

Boot counting with a check of the login screen, a `try-system` command for one-boot trials, and the
driver's version as a switch inhibitor. All work in virtual machines ([[RUN-20261226-hrrwzc]]). In
rebelfleet's checkout, uncommitted: `_curiosity/boot.nix`, its two scripts and a test; 110 tests
pass and the system builds. My calls: two tries, not one, so that a single unlucky power-off does
not cost an update; the driver's version alone as the inhibitor, as a kernel change is harmless live.

Ank asked why Linux has 61 GiB of memory: the GPU reservation is at about 64 GB again.
