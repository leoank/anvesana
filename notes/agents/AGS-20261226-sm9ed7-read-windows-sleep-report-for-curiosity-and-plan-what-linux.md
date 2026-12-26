---
id: AGS-20261226-sm9ed7
type: agent_session
schema_version: 1
title: read Windows' sleep report for curiosity and plan what Linux does differently
model: claude-opus-5-6
harness: claude-code
session_id: 52c7d500-9084-4ea7-8194-408668ce534a
host: curiosity
started: 2026-12-26T23:19+00:00
active: 2026-12-26T23:20+00:00
finished: 2026-12-26T23:36+00:00
created_entities: [EXP-20261226-sm9r30, RUN-20261226-sma0sq, RUN-20261226-sma2zc]
edited_entities: [PHS-20261222-ffbyee]
outcome: done          # done | failed | aborted | pending
created: 2026-12-26
author: agent:claude
---

## Task

Ank did the Windows visit: check that Linux has its memory back, and read the sleep report
(*Suspend 2* of [[PHS-20261222-ffbyee]]).

## What happened

Memory: 120 GiB, from 61. Windows sleeps at 0.29 W in the deepest state ([[RUN-20261226-sma0sq]]), so
the rest is Linux's to fix. New experiment [[EXP-20261226-sm9r30]]; the GPU's
reservation is ruled out as the cause ([[RUN-20261226-sma2zc]]). Next is the devices' power states.
