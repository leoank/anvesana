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
active: 2026-12-27T00:37+00:00
finished: 2026-12-27T00:39+00:00
created_entities: [EXP-20261226-taxbtq, RUN-20261226-taxddh]
edited_entities: [PHS-20261222-ffbyee]
outcome: done          # done | failed | aborted | pending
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

Login screen: PipeWire 1.6.6 crashed in `module-x11-bell` as the greeter's X server closed (`coredumpctl
info`); 1.6.10 fixed that function and curiosity has 1.6.12. The last crash is of 21 December, with none in
the five boots after the update. Both gnome-shell crashes (4 and 21 December) came within a second of a
PipeWire crash, in the camera monitor that reconnects to it; that code is the same in GNOME 51.1, so
another PipeWire crash could bring it back.
