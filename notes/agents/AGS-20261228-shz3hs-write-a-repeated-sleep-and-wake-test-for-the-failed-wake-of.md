---
id: AGS-20261228-shz3hs
type: agent_session
schema_version: 1
title: write a repeated sleep and wake test for the failed wake of curiosity
model: claude-opus-5-6
harness: claude-code
session_id: 52c7d500-9084-4ea7-8194-408668ce534a
host: curiosity
started: 2026-12-28T23:16+00:00
active: 2026-12-30T22:47+00:00
finished: null
created_entities: [EXP-20261228-shz468, RUN-20261228-shz5mb, RUN-20261228-shz5ww, RUN-20261228-shz64x, EXP-20261230-rfxeyn, RUN-20261230-rfxfst, RUN-20261230-rfxfdx]
edited_entities: [PHS-20261222-ffbyee]
outcome: pending          # done | failed | aborted | pending
created: 2026-12-28
author: agent:claude
---

## Task

Ank: go ahead with the wake test (Suspend 5 of [[PHS-20261222-ffbyee]]).

## What happened

One script for three runs: short sleeps by the lid, a night by the lid, short sleeps by a timer. Rehearsed the timer
and night kinds on stand-in files, without root; the real files that need root are untested until Ank runs it.

Ank then reported that it hangs when the power button is pressed while waking, before any run was made; added as H4. The
logs showed a second failed wake and a sleep at 20 W. `scripts/msi-mystic-light.py` now runs on Linux.
