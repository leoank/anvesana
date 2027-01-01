---
id: AGS-20261230-s6j90g
type: agent_session
schema_version: 1
title: stop the panel going dark after login and on wake
model: claude-opus-5-6
harness: claude-code
session_id: 52c7d500-9084-4ea7-8194-408668ce534a
host: curiosity
started: 2026-12-30T22:56+00:00
active: 2026-12-30T23:13+00:00
finished: null
created_entities: [EXP-20261230-s6j9t6, RUN-20261230-s6jajb, RUN-20261230-s8jkg9, RUN-20261230-shvs3m, RUN-20270101-q2v0xv]
edited_entities: [PHS-20261222-ffbyee]
outcome: pending          # done | failed | aborted | pending
created: 2026-12-30
author: agent:claude
---

## Task

Ank: start the experiment on the screen going dark on wakes and at login ([[PHS-20261222-ffbyee]]).

## What happened

Read how mutter picks a mode and wrote the first run, for Ank to watch. Mutter accepts all its modes; no switch was made.

The answers reversed my prediction, and 60 Hz proved worth 1.6 W, so it is the mode stored. On Ank's go-ahead I added it to
`~/.config/monitors.xml`, the old file kept beside it.
