---
id: AGS-20261122-327acy
type: agent_session
schema_version: 1
title: write up archiving Windows and dual-booting NixOS on curiosity
model: "claude-opus-5-5"
harness: "claude-code"
started: 2026-11-22T02:47+00:00
finished: 2026-11-22T02:50+00:00
created_entities: [DOC-20261122-327b2e]
edited_entities: []
outcome: done             # done | failed | aborted | pending
created: 2026-11-22
author: agent:claude
---

## Task
Ank asked for a write-up, with every Windows step, of archiving the Windows install (to the lab NFS store, without a full 1.8 TB image, preferably from Windows) and dual-booting NixOS first, NixOS only later.

## What happened
- Read the disk layout: C: is 1.8 TB BitLocker (TPM+PIN, recovery key stored 2026-11-06), plus a 300 MB ESP, WinRE and a 26 GB `BIOS_RVY` partition. SPARKDATA has 36 GB free.
- Found `/sys/firmware/efi/efivars` empty on the live system: Linux can't write boot entries here, so the plan adds NixOS's from Windows with `bcdedit`, and BIOS updates likely need Windows.
- Chose a DISM WIM capture from WinRE over `wbadmin` (its restore rewrites the whole disk) and over a raw image (1.8 TB of incompressible ciphertext). Proposed 250 GB for Windows and a 1 GB XBOOTLDR for NixOS. Left the filesystem, LUKS and swap to neusis.
- Wrote [[DOC-20261122-327b2e]]. Steps A5 and D change Windows outside `rtx-spark-state.ps1` ([[ADR-0016]]); offered to add them as actions.
