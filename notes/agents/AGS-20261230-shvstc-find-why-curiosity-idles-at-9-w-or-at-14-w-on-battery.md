---
id: AGS-20261230-shvstc
type: agent_session
schema_version: 1
title: find why curiosity idles at 9 W or at 14 W on battery
model: claude-opus-5-6
harness: claude-code
session_id: 52c7d500-9084-4ea7-8194-408668ce534a
host: curiosity
started: 2026-12-30T23:15+00:00
active: 2027-01-01T21:01+00:00
finished: null
created_entities: [EXP-20261230-shvtg8, RUN-20261230-shvvxt, RUN-20270101-q2tnzf]
edited_entities: []
outcome: pending          # done | failed | aborted | pending
created: 2026-12-30
author: agent:claude
---

## Task

Ank: look into the idle power anomaly, 9 W at times and 14-16 W at others.

## What happened

Read the metrics on ghost001 over ssh first (queries only); they split it in two. Wrote a guided test for the quiet 16 W.
