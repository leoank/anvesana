---
id: AGS-20261227-0q041a
type: agent_session
schema_version: 1
title: "why Linux draws 15 W in the state Windows sleeps in: read the kernel, the driver and upstream"
model: claude-opus-5-6
harness: claude-code
session_id: 52c7d500-9084-4ea7-8194-408668ce534a
host: curiosity
started: 2026-12-27T00:39+00:00
active: 2026-12-27T17:57+00:00
finished: null
created_entities: [RUN-20261227-1afv9t, RUN-20261227-1rn4sh]
edited_entities: [EXP-20261226-sm9r30]
outcome: pending          # done | failed | aborted | pending
created: 2026-12-27
author: agent:claude
---

## Task

Ank: start the research of [[EXP-20261226-sm9r30]].

## What happened

Read NVIDIA's kernels 1022 and 1028, its sleep changes, the driver's issues and other N1X owners' reports.
Two first leads were wrong and are not in the plan: 1022 already has most of 1028's sleep work, and
NVIDIA's USB power code is in use here. The third fits: the SSD's PCIe link has no power states, and the
same laptop sleeps at 0.69 W elsewhere with them. The test
confirms it: 0.43 W over 9 minutes, against 14.9 W ([[RUN-20261227-1rn4sh]]). A night drew
0.34 W. The fix is in `nix/n1x.nix`: the module `n1x-nvme-link` and `nvme.quirks`, with the old
workaround kept behind `n1x.s2idleSystemState = false`. A curiosity built from it slept by
the lid at about 1 W at most. That trial also showed that the firmware refuses EFI variable writes after such a
sleep until a restart. Ank accepted that; it is in `docs/n1x-linux.md`. I first had the write tested with a value that was already
set, which systemd skips, so it passed without testing anything.
