---
id: DOC-20261122-327b2e
type: doc
schema_version: 1
title: Archive Windows and dual-boot NixOS on curiosity
kind: proposal               # meeting | proposal | report | admin | logistics | note
status: draft             # draft | final | archived
date: 2026-11-30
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

**Changed on 2026-11-30:** the archive of C: is now taken from the NixOS live USB with wimlib,
written straight to the lab share, instead of from Windows' recovery environment (WinRE) to a
USB drive. There's no USB drive big enough, and WinRE has no network on this laptop. Parts B
and C now run in a single live-USB session.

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
  space doesn't compress and looks the same as data. The archive is instead taken from the
  *unlocked* volume, as files, into a WIM. Linux's `cryptsetup` opens BitLocker with the
  48-digit recovery password, and wimlib reads NTFS directly. That captures only the used
  space, compressed.
- **Linux can't edit boot entries on this machine.** `/sys/firmware/efi/efivars` is empty on
  the live system, so the NixOS installer can't register its boot loader. The entry is added
  from Windows (`bcdedit`) or in the firmware setup. This probably also means fwupd can't apply
  BIOS capsules, so BIOS updates need Windows. That is one reason to keep a small Windows.
- **The ESP is only 300 MB.** That is too small for several NixOS kernels and initrds. NixOS
  gets its own 1 GB boot partition (XBOOTLDR) in the freed space, and the ESP holds only the
  boot loader.

### Where the archive goes
The lab's CephFS store, shared over SMB as `\\cephfs\cephfs` (`cephfs` is a CNAME for
`cephfs-cifs1.lmb.internal`). Only **`kumar/`** on it is Ank's, so nothing else at the top
level is touched. Everything for this machine goes under `kumar/curiosity/`. On Windows, the
share is mapped as **Z:** (persistent, using a credential saved with `cmdkey`).

### Why a WIM, taken from the live USB
- **Windows' "System image backup" (`wbadmin`)** restores by rewriting the *whole disk*,
  which would wipe NixOS.
- **A WIM** is file-based and compressed. It holds only C:'s used space, and it restores into
  any NTFS partition big enough for the data, leaving the other partitions alone. This is how
  OEMs image machines. Windows' DISM and Linux's wimlib write the same format, so a WIM
  captured with wimlib restores with `dism /Apply-Image` too.
- **Why not WinRE (the original plan):** DISM has to capture an offline Windows, which on this
  machine means WinRE. But WinRE has no Wi-Fi driver, and the laptop has no Ethernet port, so
  the WIM would have to go to a USB drive as big as C:'s used space. There isn't one.
- **From the live USB** Windows is just as offline (shut down cleanly), the network works,
  and the WIM goes straight to the share. wimlib's NTFS mode (NTFS-3G) keeps permissions,
  alternate data streams, reparse points and short names, as DISM does. nixpkgs' `wimlib` is
  built with NTFS-3G.
- **Not chosen:** capturing from a System Restore (VSS) snapshot of the running Windows.
  It needs no reboot, but the copy is only crash-consistent.

### Clean-up before the archive and shrink (done 2026-11-30)
C: went from 854 GB used to about 247 GB, of which 124 GB is the page file. The admin
clean-up below should bring it to about 110–120 GB.
- **Removed:** the WSL Ubuntu-24.04 distro (325 GB vhdx, 181 GB of it Nix store garbage), the
  Hermes Agent app and its 130 GB of models, `~\.cache\anvesana\models` (gpt-oss 20B/120B,
  70 GB), Temp, the uv cache, installers in Downloads, and the Recycle Bin.
- **Kept, on the share at `kumar/curiosity/`** (each folder has a `SHA256SUMS` that was checked
  after the copy):
  - `wsl-archive/home-ank.tar.gz`: WSL home without models and caches. It holds the repo
    working trees with their ignored files, the build logs, `acpi/`, `anvesana-results/`,
    `k/nv`, `vmtest/`, `delta.txt`, `pinctrl-mt8901.txt` and `spi-hid-v4.mbox`.
  - `wsl-archive/bundles/`: `--all` git bundles of anvesana, neusis and spihid.
  - `wsl-archive/iso/`: the curiosity, gnome-n1x and minimal live ISOs (five builds).
  - `anvesana-data/`: the untracked photos from `anvesana/data/`.
- **Repos checked first:** every commit in the WSL and Windows clones of anvesana and neusis
  is on GitHub. The 9 commits that looked unpushed in the Windows neusis clone are rebased
  copies of `origin/neusis/curiosity`, with the same tree. The uncommitted changes in WSL match
  `origin/exp/nvpcf-throttle` (anvesana) and `origin/main` (neusis). spihid was the
  upstream v4 patch series applied from the mbox.
- **Admin clean-up:** `C:\Users\Ank Kumar\cleanup-admin.ps1`, run elevated (started
  2026-11-30), then reboot. It removes `$WinREAgent`, the Windows Update, Office and NVIDIA
  App download caches, and the two unused old NVIDIA display driver packages (`oem14.inf`
  nv_msi_woa 32.0.16.1662 and `oem81.inf` nv_msi_woaig 32.0.16.2101; the GPU now uses
  `oem118.inf`, 32.0.16.2114). It then runs DISM component clean-up and sets the page file to
  a fixed 16 GB. It lists System Restore's storage and leaves it alone ([[ADR-0016]]).

### BIOS 111 and the drivers that came with it (2026-11-30)
- **BIOS G2621NMS.111** ("Add Linux support", 2026-11-11) is flashed. The firmware records
  the update as successful.
  - Windows Update had already delivered the same capsule, byte for byte, as MSI's "System
    Hardware Update". The firmware rejected it on restart (`LastAttemptStatus 0xC021005C`,
    on battery at the time, cause not confirmed).
  - The BIOS's *Load Capsule From USB* only reads **FAT32**, and SPARKDATA is exFAT. So
    SPARKDATA was backed up, formatted FAT32 to flash from, then formatted back to exFAT,
    labelled SPARKDATA, with its files restored and hash-checked. The initrd finds it by
    label and mounts it as exFAT (ADR-0020 in neusis).
  - A flash resets BIOS settings to defaults.
- **The same MSI update replaced 20 of the 35 third-party drivers in use.** These include:
  - GPU/NPU 32.0.16.1662 → 32.0.16.2114
  - the audio chain: nvasd 2.23 → 2.34, SoundWire 2.9 → 2.23, nvadsp 2.28 → 2.33, DTS APO
    2.5.30 → 2.5.32, Realtek MSI extension 10.0.407.1 → 10.0.447.1 (with a different
    `RTKDAT_1462.dat`), Voice Clarity → 1.0.4.55794
  - the platform drivers: nvpep 2.11 → 2.17.1.1, SPI, I2C, GPIO, nvSCP, nvsrootmbx, xHCI
    filter, MeTelemetry
  - new: nvsspm 2.2.0.0 (System Services Power Manager)
  - MediaTek Wi-Fi 6.4.0.3912 and Bluetooth 1.1148

  The colour profiles didn't change.
- **Where the copies are** (OneDrive `sparkdata/`):
  - `drivers/`: the 71 packages exported before the update. Windows baselines taken
    before 2026-11-30 ran on these.
  - `drivers_20261130/`: all 128 packages after it, checked file by file against the
    DriverStore.
  - `sound/`: both tuning-file versions. The new ones are named `*-10.0.447.1.dat`; SPARKDATA's
    `sound/` has them too.
- **For the experiments:** Windows measurements from now on use the new drivers. This
  matters for the speaker sweep ([[EXP-20261121-h11gbm]]: the new tuning file; turn Voice
  Clarity/audio enhancements off for the Yeti). It also matters for Windows baselines in
  [[EXP-20261118-ejmvrd]], where the power drivers (nvpep, nvsspm) changed most.

### Stage 1, part A: on Windows, before anything changes
1. **Finish the work that needs Windows:**
   - [ ] **Speakers ([[EXP-20261121-h11gbm]]):** use the same Yeti position and gain as on Linux.
     From the anvesana checkout:
     `uv run --with sounddevice python scripts/speaker-sweep.py measure notes/runs/<run>/windows`.
   - [x] **Colour profiles:** `C:\Windows\System32\spool\drivers\color\*.icm`, copied (2026-11-30).
   - [x] **Speaker tuning file** (`RTKDAT*` from the DriverStore), copied (2026-11-30).
   - [ ] **Any Windows baseline still missing** for [[EXP-20261118-ejmvrd]].
2. [x] **BIOS:** G2621NMS.111 flashed (2026-11-30); see the BIOS section above.
3. **Check the BitLocker recovery key.** In an elevated PowerShell, `manage-bde -protectors
   -get C:` lists the 48-digit recovery password. Check it matches the copy you keep off the
   machine (stored on 2026-11-06). Part B needs it to unlock C: from Linux.
4. [x] **Drivers exported** (`pnputil /export-driver`), 2026-11-30. They're also in the WIM.
5. **Turn hibernation and Fast Startup off.** This leaves C: cleanly shut down, which
   NTFS-3G needs before it will read the volume. It also removes `hiberfil.sys` (an unmovable
   file that blocks the shrink), and stops Windows half-hibernating the hardware Linux boots
   into. In an elevated PowerShell: `powercfg /h off`.
6. **Run the clean-up script** (above) and reboot.
7. **Shut down** (Start → Power → Shut down), not Restart, and boot the live USB.

### Stage 1, part B: archive C: from the live USB
Everything runs as root, so Ank runs it. Join the lab Wi-Fi first. Then:
```
sudo -i
nix shell nixpkgs#wimlib nixpkgs#cifs-utils nixpkgs#cryptsetup nixpkgs#gptfdisk nixpkgs#zstd

# the share; asks for the lab password
mkdir -p /mnt/ceph
mount -t cifs //cephfs.lmb.internal/cephfs /mnt/ceph -o username=<lab user>,domain=<DOMAIN>
mkdir -p /mnt/ceph/kumar/curiosity && cd /mnt/ceph/kumar/curiosity

# unlock C: read-only with the 48-digit recovery password (with its dashes)
cryptsetup bitlkDump /dev/nvme0n1p3          # protectors; a "Recovery passphrase" must be listed
cryptsetup bitlkOpen --readonly /dev/nvme0n1p3 winc
```
Leave out the files Windows recreates, as DISM does by default:
```
cat > /root/wimcapture.ini <<'EOF'
[ExclusionList]
\$ntfs.log
\hiberfil.sys
\pagefile.sys
\swapfile.sys
\System Volume Information
\RECYCLER
\$Recycle.Bin
\Windows\CSC
EOF
```
Capture. A source that's a block device makes wimlib read NTFS directly. Expect about an
hour for ~110 GB of data; Wi-Fi sets the pace:
```
wimcapture /dev/mapper/winc windows-c.wim "curiosity C: $(date +%F)" \
  --config=/root/wimcapture.ini --compress=LZX --check
wiminfo windows-c.wim
wimverify windows-c.wim
```
If wimcapture refuses with "volume is hibernated" or "unclean", boot Windows, run
`powercfg /h off` again, and shut down (not restart).

The WIM holds C:'s files decrypted, so it must be kept like the laptop itself: only in
`kumar/`.

### Stage 1, part C: the small partitions, in the same session
These copies are small, about 28 GB before compression:
```
cd /mnt/ceph/kumar/curiosity
sgdisk --backup=gpt-nvme0n1.bin /dev/nvme0n1
sfdisk --dump /dev/nvme0n1 > partitions.sfdisk
for p in 1 2 4 5; do dd if=/dev/nvme0n1p$p bs=4M status=progress | zstd -T0 -10 > nvme0n1p$p.img.zst; done
sha256sum windows-c.wim gpt-nvme0n1.bin partitions.sfdisk nvme0n1p*.img.zst > SHA256SUMS
cryptsetup close winc
cd / && umount /mnt/ceph
```
Name the files in the `sha256sum` line; a `*` would also try to hash the `wsl-archive/` and
`anvesana-data/` folders.

### Stage 1, part D: shrink Windows
**Target size:** Windows about **250 GB**; NixOS gets the remaining ~1.5 TB. After the
clean-up, C: uses only about 110–120 GB.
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
   - set the page file back to 16 GB afterwards. Leave System Restore alone: turning it off
     deletes the restore points that [[ADR-0016]]'s steps rely on.
4. Leave the freed space **unallocated**. The NixOS install partitions it.

[[ADR-0016]] says Windows changes go through `scripts/rtx-spark-state.ps1` with a journal.
Steps A5, A6 and D aren't in that script. Claude can add them as actions if the journal
should record them.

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
- **Restoring Windows into a free partition.** The files go back from Linux, where the
  share is reachable, and the boot files come from the Windows installer:
  1. From NixOS or the live USB, make an NTFS partition at least as big as the WIM's data
     (`wiminfo` shows the total), mount the share, and apply:
     ```
     nix shell nixpkgs#wimlib nixpkgs#ntfs3g
     mkfs.ntfs -f -L Windows /dev/nvme0n1pN
     wimapply /mnt/ceph/kumar/curiosity/windows-c.wim 1 /dev/nvme0n1pN
     ```
  2. Boot the Windows 11 ARM64 USB, press **Shift+F10**, and in `diskpart` assign the new
     partition W: and the ESP S:. Then `bcdboot W:\Windows /s S: /f UEFI`.
  3. The restored Windows isn't BitLocker-encrypted; turn it on again if wanted. Activation
     comes back by itself, because the license is tied to the hardware.
  4. If p4 or p5 were deleted, write them back from their `.img.zst` copies (`zstd -dc … |
     dd of=…`) into partitions of the same size.
- **Factory reset instead:** if `BIOS_RVY` is MSI's recovery partition, its boot-time key
  (often F3 on MSI) gives a factory Windows without the archive. Not tested on this model.

## Next steps
- [x] Clear C: before the archive: WSL, hermes, model caches, temp; WSL files kept on `kumar/curiosity/` (2026-11-30)
- [x] Flash G2621NMS.111; re-export drivers and save the new tuning files (A2, 2026-11-30)
- [ ] Finish the Windows-side work: speaker sweep, any missing baselines (A1), noting the 2026-11-30 driver set
- [ ] Run `cleanup-admin.ps1` elevated and reboot; `powercfg /h off`; shut down (A5–A7)
- [ ] From the live USB: capture `windows-c.wim` to `kumar/curiosity/`, `wimverify`, image the small partitions, `SHA256SUMS` (B, C)
- [ ] Shrink C: to about 250 GB (D)
- [ ] Settle the install design in neusis (filesystem, LUKS, swap); new ADR superseding ADR-0014's no-install rule
- [ ] Install NixOS, add the boot entry from Windows, fix the clock (E)
