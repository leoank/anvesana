---
id: AGS-20261130-qm47vg
type: agent_session
schema_version: 1
title: Flash BIOS 111 on curiosity and check what the MSI Windows update changed
model: "claude-opus-5-5"
harness: "claude-code"
started: 2026-11-30T21:30+00:00
finished: 2026-11-30T21:35+00:00
created_entities: []
edited_entities: [DOC-20261122-327b2e]
outcome: done             # done | failed | aborted | pending
created: 2026-11-30
author: agent:claude
---

## Task
Ank's BIOS 111 capsule on SPARKDATA didn't show up in the BIOS. Diagnose and get it flashed without losing what's on SPARKDATA, say what the day's Windows updates changed, and check that the colour profiles, sound files and drivers Ank saved still match the system. Follows [[AGS-20261130-kh08kj]].

## What happened
- Diagnosed the cause: SPARKDATA is exFAT, and MSI's quick guide (in the 111 download) needs FAT32 for *Load Capsule From USB*.
- Found that Windows Update's MSI "System Hardware Update" carried the same `G2621NMS.cap` (identical SHA256). The firmware rejected it on the 20:53 restart (`LastAttemptStatus 0xC021005C`), and the BIOS stayed on 10B.
- Checked neusis's curiosity.nix before reformatting: the initrd finds SPARKDATA by label and mounts it with `-t exfat`.
- Backed SPARKDATA up to OneDrive as Ank asked (22 files, hash-checked) and formatted it FAT32 with the capsule at its root. Ank flashed; the BIOS now reports G2621NMS.111 and the firmware status is 0. Then formatted SPARKDATA back to exFAT with the label SPARKDATA, restored and hash-checked the files, and deleted the backup at Ank's request (OneDrive's recycle bin still holds it).
- Compared the system against Ank's copies. The 14 colour profiles are unchanged. The MSI update staged 57 driver packages; 20 of the 35 drivers in use changed (GPU, the audio chain including a new `RTKDAT_1462.dat`, NVIDIA platform drivers, MediaTek), and nvsspm is new. Saved the new tuning files as `*-10.0.447.1.dat` in OneDrive `sparkdata/sound` and on SPARKDATA. Ank's new export `drivers_20261130` matches the DriverStore file for file (128 packages).
- Added the now-unused `oem81.inf` (nv_msi_woaig 32.0.16.2101) to `cleanup-admin.ps1` next to `oem14.inf`. Ank started the script.
- Recorded all of this in [[DOC-20261122-327b2e]], including what it means for [[EXP-20261121-h11gbm]] and [[EXP-20261118-ejmvrd]]: Windows measurements from now on run on the new drivers.
