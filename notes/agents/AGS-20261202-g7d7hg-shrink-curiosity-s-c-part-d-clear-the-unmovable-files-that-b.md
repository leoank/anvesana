---
id: AGS-20261202-g7d7hg
type: agent_session
schema_version: 1
title: "Shrink curiosity's C: (part D): clear the unmovable files that block diskpart"
model: "claude-opus-5-5"
harness: "claude-code"
started: 2026-12-02T14:30+00:00
finished: 2026-12-02T15:29+00:00
created_entities: []
edited_entities: [DOC-20261122-327b2e]
outcome: done             # done | failed | aborted | pending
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
  3. `\pagefile.sys` at ~626 GB: removing the page-file setting and rebooting (below).
- **Decided without a separate ADR:** deleting the 30/11 and 20/11 restore points. System
  Restore stays on, so [[ADR-0016]] holds; its gate needs only a restore point made today
  (`rtx-spark-state.ps1`), and the 02/12 14:24 one is kept. `windows-c.wim` (2026-12-01) is the
  real rollback; the 20/11 point predated the BIOS 111 driver set anyway.
- **The page file is 64 GB** (`Win32_PageFileUsage` AllocatedBaseSize 65536), not the fixed
  16 GB `cleanup-admin.ps1` was meant to set.
- **After the first handoff:** the page-file removal worked (no `pagefile.sys` after the 14:48
  reboot), but `querymax` dropped to 1,219,186 MB. The blocker was `\$Extend\$Deleted\…` at
  ~690 GB: the journal Windows recreated at boot, deleted again, still held open while Search or
  Defender opened a new one. Shrank 1,219,186 MB at once (shrinks add up and the free space
  stays at the end), rebooted without touching the journal, and `querymax` was 384,576 MB;
  shrank 380,814 MB.
- **The 250 GB target was wrong arithmetic in the doc:** diskpart's MB are MiB and C: was
  1,880 GiB, so 1,600,000 MB leaves 318 GiB. Ank asked for 250 GiB. After another reboot with the
  page file off, `querymax` was 3,762 MB, with a `$Mft` fragment at ~314 GiB as the last
  unmovable file. Windows can't move the MFT online, `ntfsresize` can't go through BitLocker,
  and the remaining route is restoring `windows-c.wim` into a new partition. I recommended
  keeping 318 GiB and Ank agreed.
- `New-CimInstance` for the page file failed with "Type mismatch for property InitialSize":
  the sizes need `[uint32]` (as `cleanup-admin.ps1` has). Fixed; the page file is 16,384 MB.
- **Final layout (checked 15:27):** p3 341,160,493,056 bytes (318 GiB, ~96 GiB used); the free
  space is 1,677,721,600,000 bytes (1.53 TiB) between p3 and p4, unallocated. Recorded all this
  in part D of [[DOC-20261122-327b2e]] with the blocker table and the event 259 method, and
  ticked the shrink in *Next steps*.

## Next
Part E: settle the neusis install design (filesystem, LUKS, swap) and the ADR that supersedes
ADR-0014's no-install rule, then install from the live USB into the free space.
