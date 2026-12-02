---
id: AGS-20261202-g7d7hg
type: agent_session
schema_version: 1
title: "Shrink curiosity's C: (part D): clear the unmovable files that block diskpart"
model: "claude-opus-5-5"
harness: "claude-code"
started: 2026-12-02T14:30+00:00
finished: null
created_entities: []
edited_entities: []
outcome: pending          # done | failed | aborted | pending
created: 2026-12-02
author: agent:claude
---

## Task
Part D of [[DOC-20261122-327b2e]]: shrink curiosity's C: to about 250 GB (`shrink desired=1600000`)
so NixOS gets ~1.5 TB, and check that BitLocker protection resumed. Ank runs the elevated
commands and pastes the output; I read the shrink diagnostics and say what to clear next.

## What happened
- **BitLocker is resumed.** `manage-bde -status C:` (2026-12-02): "Protection On", protectors
  are only Numerical Password and TPM And PIN; the clear key from 2026-12-01 is gone. That
  check in part D is done.
- **`shrink querymax` started at 1,039,629 MB** (C: would stay ~865 GB). Each `querymax` logs
  Application event 259 naming the last unmovable file; non-elevated
  `Get-WinEvent -FilterHashtable @{LogName='Application';Id=259} -MaxEvents 1` reads it. Blockers,
  in the order they were cleared:
  1. `\System Volume Information\{27e04344-ecd4-11f1-…}{3808876b-…}`, a System Restore diff-area
     file at ~865 GB. Its first GUID is not a shadow copy ID; it is a v1 UUID whose timestamp
     (2026-11-30 15:38:57 UTC) matched the restore point of 30/11 15:43:40. Deleted that one
     (`vssadmin delete shadows /shadow="{f30d435e-…}"`, quoted because PowerShell parses `{}`).
     `querymax` did not change: the file stayed, because the older 20/11 restore point still
     needs the copy-on-write blocks in the newer one's diff area. Deleted the oldest
     (`vssadmin delete shadows /for=C: /oldest`) too → **1,141,540 MB**.
  2. `\$Extend\$UsnJrnl:$J` (NTFS change journal) at ~765 GB. `fsutil usn deletejournal /d C:`
     → **1,284,459 MB** (C: ~627 GB).
  3. `\pagefile.sys` at ~626 GB: the current blocker.
- **Decided without a separate ADR:** deleting the 30/11 and 20/11 restore points. System
  Restore stays on, so [[ADR-0016]] holds; its gate needs only a restore point made today
  (`rtx-spark-state.ps1`), and the 02/12 14:24 one is kept. `windows-c.wim` (2026-12-01) is the
  real rollback; the 20/11 point predated the BIOS 111 driver set anyway.
- **The page file is 64 GB** (`Win32_PageFileUsage` AllocatedBaseSize 65536), not the fixed
  16 GB `cleanup-admin.ps1` was meant to set.

## Where to continue
Ank was given these steps (elevated PowerShell), not yet reported back:
1. Page file off and reboot:
   ```
   $cs = Get-CimInstance Win32_ComputerSystem
   Set-CimInstance -InputObject $cs -Property @{ AutomaticManagedPagefile = $false }
   Get-CimInstance Win32_PageFileSetting | Remove-CimInstance
   Restart-Computer
   ```
2. After the reboot: check `C:\pagefile.sys` is gone, `fsutil usn deletejournal /d C:` again
   (Windows may recreate the journal at boot), then `diskpart` → `select volume C` →
   `shrink querymax`. If ≥ ~1,600,000 MB, `shrink desired=1600000` in the same session.
3. If still short, read event 259 again. Likely next: today's restore point
   ({99442624-720d-46b3-94c4-86a3551c5c5a}, 02/12 14:24). If it blocks, delete all restore
   points, shrink, then make a new one with `rtx-spark-state.ps1 restore-point`. After that,
   `defrag C: /X` per D3.
4. After the shrink: page file back to a fixed 16 GB, then reboot:
   `New-CimInstance -ClassName Win32_PageFileSetting -Property @{ Name = 'C:\pagefile.sys'; InitialSize = 16384; MaximumSize = 16384 }`
5. Then update [[DOC-20261122-327b2e]]: tick the BitLocker check, record the blockers above in
   part D3 (restore-point diff areas, USN journal, page file; event 259 as the way to find them),
   the final C: size, and leave the freed space unallocated for part E.
