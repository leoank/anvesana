---
id: AGS-20261226-tax9c8
type: agent_session
schema_version: 1
title: "phase 10: the security check and the hardware check on curiosity"
model: claude-opus-5-6
harness: claude-code
session_id: 52c7d500-9084-4ea7-8194-408668ce534a
host: curiosity
started: 2026-12-26T23:58+00:00
active: 2026-12-27T00:34+00:00
finished: null
created_entities: [EXP-20261226-taxbtq, RUN-20261226-taxddh]
edited_entities: [PHS-20261222-ffbyee]
outcome: pending          # done | failed | aborted | pending
created: 2026-12-26
author: agent:claude
---

## Task

Ank: finish the other items of [[PHS-20261222-ffbyee]] before going back to sleep power.

## What happened

Security: the disk has a passphrase, a TPM slot bound to PCR 7 with a PIN, and a recovery key slot; Ank
types the PIN at every boot. Ank's recovery key opens it (tested 2026-12-27).
Secure Boot stays off: my advice, Ank's decision.

Hardware: a guided check is written, not run ([[RUN-20261226-taxddh]]).
