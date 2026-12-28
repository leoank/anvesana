---
id: AGS-20261227-m1ffsv
type: agent_session
schema_version: 1
title: "prepare the Linux benchmark baseline of curiosity: the plan, its script and what it needs"
model: claude-opus-5-6
harness: claude-code
session_id: 52c7d500-9084-4ea7-8194-408668ce534a
host: curiosity
started: 2026-12-27T18:14+00:00
active: 2026-12-28T20:49+00:00
finished: 2026-12-28T21:04+00:00
created_entities: [EXP-20261227-m1fg0k, RUN-20261227-m1fhdd, EXP-20261227-m3mc8h, RUN-20261227-m3mdym]
edited_entities: [PHS-20261222-ffbyee]
outcome: done             # done | failed | aborted | pending
created: 2026-12-27
author: agent:claude
---

## Task

Ank: prepare the baseline plan and script now.

## What happened

Wrote the plan and scripts of [[EXP-20261227-m1fg0k]]. Looking at what the disk test measures turned up two
things: btrfs compresses its data away, so the script gives it a directory without copy-on-write; and the
SSD reads slowly. I suspected the same day's sleep fix and asked Ank to hold its PR; it was the balanced power
profile ([[EXP-20261227-m3mc8h]]). Also fixed: `bench` recorded a plugged-in laptop held at its charge limit
as running on battery.

The first part of the run (2026-12-28) had no LLM results: OpenSSL was missing in the FHS environment. After the fix
a third full run was complete. Every score repeats within its tolerance; the conclusion of [[EXP-20261227-m1fg0k]] is
a draft, and the third run was promoted to the Linux baseline at Ank's word.
