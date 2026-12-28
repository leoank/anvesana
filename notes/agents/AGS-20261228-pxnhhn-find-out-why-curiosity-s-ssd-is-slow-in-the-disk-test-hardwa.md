---
id: AGS-20261228-pxnhhn
type: agent_session
schema_version: 1
title: "find out why curiosity's SSD is slow in the disk test: hardware, software or the test"
model: claude-opus-5-6
harness: claude-code
session_id: 52c7d500-9084-4ea7-8194-408668ce534a
host: curiosity
started: 2026-12-28T20:52+00:00
active: 2026-12-28T22:38+00:00
finished: 2026-12-28T22:38+00:00
created_entities: [EXP-20261228-pxnjhh, RUN-20261228-pxnjny, RUN-20261228-pxnk2m, RUN-20261228-pz7h4m, RUN-20261228-rv6ajk]
edited_entities: [PHS-20261222-ffbyee]
outcome: done          # done | failed | aborted | pending
created: 2026-12-28
author: agent:claude
---

## Task

Ank: why is the disk slow, is it within its published specification, is it a software issue?

## What happened

Measured the SSD with fio through files, then Ank ran the root part on `cryptroot`, the raw partition and `/boot`. Its
first try stopped on a wrong sysfs name; fixed and rehearsed on a file. Its old blocks read slower than fresh files, so
I added a run on that without asking. Found: hardware fine, the disk test sends one request at a time and waits for
each write. [[EXP-20261228-pxnjhh]] is concluded as a draft for Ank to approve.
