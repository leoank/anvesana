---
id: AGS-20261222-ffnb7x
type: agent_session
schema_version: 1
title: "Daily-driver phase for curiosity, and its first item: encrypted backups to the lab's storage"
model: claude-opus-5-6
harness: claude-code
session_id: 52c7d500-9084-4ea7-8194-408668ce534a
host: curiosity
started: 2026-12-22T14:05+00:00
active: 2026-12-26T06:31+00:00
finished: 2026-12-26T06:31+00:00
created_entities: [PHS-20261222-ffbyee, EXP-20261222-fj9379, RUN-20261222-fj94x6, RUN-20261222-fj95yj, RUN-20261226-5fd24p]
edited_entities: []
outcome: done          # done | failed | aborted | pending
created: 2026-12-22
author: agent:claude
---

## Task

Ank: turn the status review of curiosity on NixOS into a phase, then start on backups,
encrypted, on the lab's teraraid as rogue mounts it.

## What happened

[[PHS-20261222-ffbyee]] created and started. For the backups: curiosity reaches teraraid's SMB
server (nfs1, port 445) without rogue's detour through bbaum-pc-5; about 1.3 GB outside
~/.cache is worth keeping; the lab's rules keep personal data off its network storage, so
where the backup goes and what it holds is Ank's to decide before the module is written.

Ank chose work only, to teraraid3. neusis branch neusis/curiosity-backup (a393ec9, pushed): NixOS's
restic service every three hours, skipped when the lab is unreachable, with an alert after 7
days without a success. My calls: that threshold, keeping 14 daily, 8 weekly and 12 monthly
snapshots, and leaving out ~/Documents and the nixpkgs clone. The rehearsal
[[RUN-20261222-fj94x6]] restores every file.

Deployed and tested: restored on curiosity ([[RUN-20261222-fj95yj]]) and on rogue
([[RUN-20261226-5fd24p]]), and the stale-backup alert arrives by email. It had failed at first: the
shared secret held a key without its name. The backup was ported to rebelfleet with the fleet.
