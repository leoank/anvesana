---
id: DOC-20261122-327b2e
type: doc
schema_version: 1
title: Archive Windows and dual-boot NixOS on curiosity
kind: proposal               # meeting | proposal | report | admin | logistics | note
status: draft             # draft | final | archived
date: 2026-11-22
project: null
created: 2026-11-22
author: agent:claude
tags: []
sync: {provider: gdoc, mode: publish}
---

## Purpose
This is Ank's checklist for moving curiosity (bbaum-pc-7) from the NixOS live USB to NixOS
installed on the NVMe, in two stages:
1. **Dual boot.** Archive Windows, shrink it, and install NixOS next to it.
2. **Later, NixOS only.** Remove Windows and keep the archive on the lab storage so Windows
   can be put back.

Most steps run on Windows, so they are written out with the exact commands. Installing NixOS
on the NVMe changes the decision in [[ADR-0014]] ("nothing is installed on the laptop's NVMe").
Once the install layout is settled, that change becomes a new ADR.

## Body

### What the disk holds now

| Partition | Size | Contents | What happens to it |
|---|---|---|---|
| p1 | 300 MB | EFI system partition (FAT, `SYSTEM`) | Kept and shared by both systems; image it |
| p2 | 128 MB | Microsoft reserved | Kept; image it |
| p3 | 1.8 TB | Windows C:, BitLocker (TPM+PIN) | Archived as a WIM, then shrunk |
| p4 | 1.1 GB | WinRE tools | Kept; image it |
| p5 | 26 GB | `BIOS_RVY`, probably MSI's factory recovery | Kept; image it |

Three facts shape the plan:
- **BitLocker.** Imaging the whole encrypted C: would copy all 1.8 TB, because encrypted free
  space doesn't compress and looks the same as data. The archive is instead taken from
  *inside* the unlocked volume, as files, with Windows' own DISM. That captures only the
  used space, compressed, and needs no decryption.
- **Linux can't edit boot entries on this machine.** `/sys/firmware/efi/efivars` is empty on
  the live system, so the NixOS installer can't register its boot loader. The entry is added
  from Windows (`bcdedit`) or in the firmware setup. This probably also means fwupd can't apply
  BIOS capsules, so BIOS updates need Windows. That is one reason to keep a small Windows.
- **The ESP is only 300 MB.** That is too small for several NixOS kernels and initrds. NixOS
  gets its own 1 GB boot partition (XBOOTLDR) in the freed space, and the ESP holds only the
  boot loader.

### Why an archive from inside Windows, and why from its recovery mode
- **Windows' "System image backup" (`wbadmin`)** runs from the desktop and can write
  straight to a network share. But restoring it rewrites the *whole disk*, which would wipe
  NixOS. It also restores from a share only if WinRE has network drivers, and this laptop has
  only Wi-Fi.
- **A DISM capture (a `.wim` file)** is file-based and compressed. It holds only C:'s used
  space, and it restores into any NTFS partition big enough for the data, leaving the other
  partitions alone. This is how OEMs image machines. It has to be taken while Windows isn't
  running, from Windows' own recovery environment (WinRE), so this is still Windows' own
  tool and needs no extra software.
- **Where it goes:** WinRE has no Wi-Fi, so the WIM goes to a USB drive first. Afterwards it
  is copied to the lab's NFS store from Linux, or from any machine that mounts that store.
  SPARKDATA has only 36 GB free, so use a separate USB drive with at least as much free space
  as C: has used (exFAT or NTFS, not FAT32).

### Stage 1, part A: on Windows, before anything changes
1. **Finish the work that needs Windows:**
   - **Speakers ([[EXP-20261121-h11gbm]]):** use the same Yeti position and gain as on Linux.
     From the anvesana checkout:
     `uv run --with sounddevice python scripts/speaker-sweep.py measure notes/runs/<run>/windows`.
   - **Colour profiles:** copy `C:\Windows\System32\spool\drivers\color\*.icm` to SPARKDATA.
   - **Speaker tuning file:**
     `Get-ChildItem C:\Windows\System32\DriverStore -Recurse -Filter 'RTKDAT*' | Copy-Item -Destination E:\curiosity\`
     (E: is SPARKDATA).
   - **Any Windows baseline still missing** for [[EXP-20261118-ejmvrd]].
2. **Check MSI support for a BIOS newer than G2621NMS.10B** and flash it now, while flashing
   is easy.
3. **Check the BitLocker recovery key.** In an elevated PowerShell, `manage-bde -protectors
   -get C:` lists the 48-digit recovery password. Check it matches the copy you keep off the
   machine (stored on 2026-11-06). WinRE asks for it in part B.
4. **Optional: export the drivers** for later Linux firmware work. They're also inside the
   WIM, but this is easier to search:
   `pnputil /export-driver * E:\curiosity\drivers`.
5. **Turn hibernation and Fast Startup off.** This leaves C: cleanly shut down for the
   capture, removes `hiberfil.sys` (an unmovable file that blocks the shrink), and stops
   Windows half-hibernating the hardware Linux boots into. In an elevated PowerShell:
   `powercfg /h off`.
6. **Note how much of C: is used** (Settings → System → Storage). The archive drive needs
   that much free space.

### Stage 1, part B: archive C: from WinRE
1. Plug in the archive USB drive.
2. Restart into the recovery environment: Settings → System → Recovery → Advanced startup →
   **Restart now**. Then Troubleshoot → Advanced options → **Command Prompt**. If it asks for
   the BitLocker recovery key, enter it so the drive gets unlocked; don't skip it.
3. Drive letters are different in WinRE. Find them:
   ```
   diskpart
   list volume
   exit
   ```
   Look for the volume labelled `BBAUM-PC-7 Windows ...` (about 1.8 TB) and the USB drive.
   Below, **W:** is Windows and **U:** is the USB drive. Use the letters `list volume` shows.
4. If W: is still locked (`dir W:\` gives "access denied"):
   `manage-bde -unlock W: -RecoveryPassword <the 48 digits>`
5. Capture. Expect a few hours for 100–200 GB:
   ```
   mkdir U:\curiosity
   dism /Capture-Image /ImageFile:U:\curiosity\windows-c.wim /CaptureDir:W:\ /Name:"curiosity C: <date>" /Compress:max /CheckIntegrity /Verify
   ```
   DISM leaves out `pagefile.sys`, `swapfile.sys`, `hiberfil.sys` and `System Volume
   Information` by default. The WIM holds the files decrypted, so the drive must be stored
   like the laptop itself.
6. Check the WIM and record a hash, then write the hash down:
   ```
   dism /Get-WimInfo /WimFile:U:\curiosity\windows-c.wim
   certutil -hashfile U:\curiosity\windows-c.wim SHA256
   ```
7. Close the window → **Continue** to boot Windows.

### Stage 1, part C: the small partitions, from the NixOS live USB
These copies are small, about 28 GB before compression. The commands run as root, so Ank runs
them. Change `/mnt/archive` to wherever the USB drive or the NFS store is mounted:
```
cd /mnt/archive/curiosity
sudo sgdisk --backup=gpt-nvme0n1.bin /dev/nvme0n1
sudo sfdisk --dump /dev/nvme0n1 > partitions.sfdisk
for p in 1 2 4 5; do sudo dd if=/dev/nvme0n1p$p bs=4M status=progress | zstd -T0 -10 > nvme0n1p$p.img.zst; done
sha256sum * > SHA256SUMS
```
Claude can then check the WIM from Linux without writing to it: `nix shell nixpkgs#wimlib -c
wimverify windows-c.wim`. Copy the whole `curiosity/` folder to the lab NFS store and check
`SHA256SUMS` there.

### Stage 1, part D: shrink Windows
**Target size:** Windows about **250 GB**; NixOS gets the remaining ~1.5 TB. Pick another
number here if you want one.
1. In an elevated PowerShell, see how far C: can shrink:
   ```
   diskpart
   select volume C
   shrink querymax
   ```
2. If `querymax` allows it, shrink. The amount is in MB; 1.8 TB minus 250 GB is about
   1,600,000 MB:
   `shrink desired=1600000`
   then `exit`. BitLocker can stay on; Windows shrinks encrypted volumes online.
3. If `querymax` is too small, an unmovable file sits near the end of the volume:
   - turn the page file off temporarily (System Properties → Advanced → Performance → Virtual
     memory → No paging file), reboot, and try again;
   - if that's still not enough, run `defrag C: /X` (consolidates free space; fine on an
     SSD) and try again;
   - turn the page file back on afterwards. Leave System Restore alone: turning it off
     deletes the restore points that [[ADR-0016]]'s steps rely on.
4. Leave the freed space **unallocated**. The NixOS install partitions it.

[[ADR-0016]] says Windows changes go through `scripts/rtx-spark-state.ps1` with a journal.
Steps A5 and D aren't in that script. Claude can add them as actions if the journal should
record them.

### Stage 1, part E: install NixOS and make it bootable
1. **From the live USB:**
   - in the free space, create a 1 GB XBOOTLDR partition (type `ea00`, FAT32) and the root
     partition;
   - install from the neusis flake, with the ESP (p1) at `/efi` and XBOOTLDR at `/boot`, and
     `boot.loader.efi.canTouchEfiVariables = false`.

   The filesystem, encryption (LUKS) and swap or hibernation are design choices for neusis,
   to settle before the install.
2. **Boot Windows** (still the firmware's default). In an elevated **cmd** (in PowerShell,
   quote the braces), add the NixOS entry and put it first:
   ```
   bcdedit /copy {bootmgr} /d "NixOS"
   bcdedit /set {<the id it printed>} path \EFI\systemd\systemd-bootaa64.efi
   bcdedit /set {fwbootmgr} displayorder {<the id>} /addfirst
   ```
   systemd-boot finds Windows Boot Manager on the ESP by itself and lists it. If the firmware
   ignores the entry, add a boot option in the BIOS setup that points at the same file.
3. **BitLocker may ask for the recovery key** the first time Windows is started through
   systemd-boot, because the measured boot chain changed. Enter it, then run
   `manage-bde -protectors -disable C: -RebootCount 1` and reboot through systemd-boot again,
   so BitLocker re-seals to the new chain. A nixpkgs update that changes systemd-boot can make
   it ask again. If that gets tiresome, start Windows from the firmware's boot menu instead.
4. **Clock:** Windows keeps the hardware clock in local time and NixOS in UTC, so in summer
   one of them is an hour off. Pick one fix:
   - in Windows, `reg add HKLM\SYSTEM\CurrentControlSet\Control\TimeZoneInformation /v RealTimeIsUniversal /t REG_QWORD /d 1 /f`;
   - or `time.hardwareClockInLocalTime = true` in NixOS.

### Stage 2, later: NixOS only, and restoring Windows from the archive
- **Removing Windows:**
  - delete p3, and grow NixOS into its space;
  - keep p1;
  - keep p4 and p5 unless the space matters;
  - remove the NixOS entry's dependence on Windows (systemd-boot stops listing Windows by
    itself);
  - keep a Windows 11 ARM64 USB installer (Microsoft publishes the ARM64 ISO) for BIOS
    updates and restores.
- **Restoring Windows into a free partition:**
  1. Boot the Windows 11 ARM64 USB, and press **Shift+F10** for a prompt.
  2. In `diskpart`, create an NTFS partition at least as big as the WIM's data and assign it
     W:. Assign the ESP S:.
  3. Run:
     ```
     dism /Apply-Image /ImageFile:U:\curiosity\windows-c.wim /Index:1 /ApplyDir:W:\
     bcdboot W:\Windows /s S: /f UEFI
     ```
  4. The restored Windows isn't BitLocker-encrypted; turn it on again if wanted. Activation
     comes back by itself, because the license is tied to the hardware.
  5. If p4 or p5 were deleted, write them back from their `.img.zst` copies (`zstd -dc … |
     dd of=…`) into partitions of the same size.
- **Factory reset instead:** if `BIOS_RVY` is MSI's recovery partition, its boot-time key
  (often F3 on MSI) gives a factory Windows without the archive. Not tested on this model.

## Next steps
- [ ] Finish the Windows-side work: speaker sweep, ICC profiles, RTKDAT, any missing baselines, the BIOS check (A1–A2)
- [ ] Choose Windows' size (250 GB proposed) and the archive USB drive
- [ ] `powercfg /h off`, capture `windows-c.wim` in WinRE, hash it (A5, B)
- [ ] Image the small partitions from Linux; `wimverify`; copy to the lab NFS store (C)
- [ ] Shrink C: (D)
- [ ] Settle the install design in neusis (filesystem, LUKS, swap); new ADR superseding ADR-0014's no-install rule
- [ ] Install NixOS, add the boot entry from Windows, fix the clock (E)
