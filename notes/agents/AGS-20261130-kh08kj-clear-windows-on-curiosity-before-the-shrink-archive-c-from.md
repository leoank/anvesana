---
id: AGS-20261130-kh08kj
type: agent_session
schema_version: 1
title: "Clear Windows on curiosity before the shrink; archive C: from the live USB to cephfs instead of WinRE"
model: "claude-opus-5-5"
harness: "claude-code"
started: 2026-11-30T17:46+00:00
finished: 2026-11-30T17:48+00:00
created_entities: []
edited_entities: [DOC-20261122-327b2e]
outcome: done             # done | failed | aborted | pending
created: 2026-11-30
author: agent:claude
---

## Task
On curiosity's Windows, before the shrink in [[DOC-20261122-327b2e]]: survey what fills C:, delete what Ank approved without losing work, keep the WSL files on the lab share, and replace the WinRE capture (no USB drive big enough) with a way to archive C: to the network.

## What happened
- Surveyed C:: 917 GB used. The biggest items were the WSL vhdx (325 GB; inside, 181 GB of Nix store garbage and 71 GB of duplicate gpt-oss models), Hermes Agent models (133 GB), `~\.cache\anvesana\models` (70 GB) and a system-managed 124 GB page file.
- Ank approved deleting WSL, hermes and the model cache, the tier-3 clean-up, and a fixed 16 GB page file.
- Checked every repo before deleting. Windows neusis's 9 "unpushed" commits are rebased copies on `origin/neusis/curiosity` (same tree). The uncommitted WSL changes match `origin/exp/nvpcf-throttle` (anvesana) and `origin/main` (neusis). spihid is the upstream v4 series from the mbox.
- Packed WSL home (without models and caches), `--all` bundles of the three repos, and the live ISOs into `wsl-archive/`. Three ISOs in the profile turned out to be byte-identical to archived ones; I deleted those after comparing hashes and moved the other two in. Then unregistered WSL and removed hermes (MSIX), the model cache, Temp, the uv cache, installers and the Recycle Bin.
- Found the share: `cephfs` is a CNAME for the SMB gateway `cephfs-cifs1.lmb.internal`. Ank saved the credential and mapped Z:, and allowed only `kumar/`. I copied the archive and the untracked `anvesana/data` photos to `Z:\kumar\curiosity\`, checked every SHA256 there, then deleted the local copies. C: is at 247 GB used.
- The harness blocked deleting under ProgramData, and the session isn't elevated. I wrote `C:\Users\Ank Kumar\cleanup-admin.ps1` for Ank to run: `$WinREAgent`, update caches, old NVIDIA driver `oem14.inf` (unused; the GPU is on `oem81.inf`), DISM component clean-up, and a fixed 16 GB page file.
- WinRE has no network on this laptop, so after weighing a USB Ethernet adapter and a VSS-snapshot capture, Ank chose capturing from the live USB. Checked that nixpkgs' `wimlib` is built with ntfs3g. Rewrote parts B and C of [[DOC-20261122-327b2e]]: `cryptsetup bitlkOpen --readonly` with the recovery password, CIFS mount, `wimcapture` in NTFS mode with DISM's default exclusions as a config file, written straight to `kumar/curiosity/`. Stage 2 restore now uses `wimapply` from Linux plus `bcdboot` from the installer. Also recorded the clean-up.
- No review opened: this is a doc-only change, as with [[AGS-20261122-327acy]]. Nothing committed.
