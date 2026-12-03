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

**Changed on 2026-12-01:** after BIOS 111, Linux can write boot entries on this machine
(tested with `efibootmgr`), so NixOS registers its own entry and the `bcdedit` step is gone.
The Windows baselines and the speaker sweep no longer have to be finished before the shrink;
they are done later from the dual boot.

**Changed on 2026-12-02:** C: was shrunk to 318 GiB, not 250 GB. An MFT fragment that
Windows can't move set the floor (part D).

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
- **Linux can edit boot entries since BIOS 111.** On the old BIOS `/sys/firmware/efi/efivars`
  was empty on the live system, so the installer couldn't register its boot loader. On BIOS 111
  it is populated, and on 2026-12-01 `efibootmgr` created an entry and put it first in
  `BootOrder` from the live USB; the test entry was then deleted. So the installer can register
  its own entry. Whether fwupd can apply BIOS capsules from Linux is untested; until it is,
  BIOS updates stay a reason to keep a small Windows.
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
1. **Work that needs Windows.** The measurements are deferred to the dual boot (2026-12-01):
   a Windows shrunk to about 250 GB doesn't change performance or the speaker profile, and
   the archive keeps the full Windows anyway.
   - [x] **Colour profiles:** `C:\Windows\System32\spool\drivers\color\*.icm`, copied (2026-11-30).
   - [x] **Speaker tuning file** (`RTKDAT*` from the DriverStore), copied (2026-11-30).
   - **Later, from the dual boot:**
     - [ ] **Speakers ([[EXP-20261121-h11gbm]]):** use the same Yeti position and gain as on
       Linux. From the anvesana checkout:
       `uv run --with sounddevice python scripts/speaker-sweep.py measure notes/runs/<run>/windows`.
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
# nixpkgs' wimlib wraps mkwinpeimg with syslinux, which is x86-only, so it doesn't
# evaluate on aarch64; swap syslinux for an empty directory (and skip the test suite)
nix shell --impure --expr '
let p = (builtins.getFlake "nixpkgs").legacyPackages.aarch64-linux;
in p.symlinkJoin {
  name = "wim-tools";
  paths = [
    ((p.wimlib.override { syslinux = p.emptyDirectory; }).overrideAttrs { doCheck = false; })
    p.cifs-utils p.cryptsetup p.gptfdisk p.zstd
  ];
}'

# the share: a credentials file, typed in without echo; no domain needed
umask 077
read -rsp 'SMB password: ' p; echo
printf 'username=kumar\npassword=%s\n' "$p" > /root/.cephcred; unset p
mkdir -p /mnt/ceph
mount.cifs //10.1.2.70/cephfs/kumar /mnt/ceph -o credentials=/root/.cephcred,rw
mkdir -p /mnt/ceph/curiosity && cd /mnt/ceph/curiosity

# unlock C: read-only, with cryptsetup patched for newer BitLocker metadata (below);
# it asks for the 48-digit recovery password (with its dashes) unless BitLocker is suspended
CS=$(nix build --impure --no-link --print-out-paths -f ~ank/workspace/repos/leoank/anvesana/main/scripts/cryptsetup-bitlk.nix | grep -- '-bin$')/bin/cryptsetup
$CS bitlkDump /dev/nvme0n1p3          # protectors; a "recovery passphrase" must be listed
$CS bitlkOpen --readonly /dev/nvme0n1p3 winc
head -c 11 /dev/mapper/winc | od -c | head -1   # must show N T F S
```
**Unlocking C: (2026-12-01).**
- **Stock cryptsetup 2.8.6 can't open C:.** It stops with "Unexpected metadata entry value
  '36' found when parsing supported Volume Master Key": Windows wrote a metadata entry type
  cryptsetup doesn't know, into a protector cryptsetup can use. (It worked before the BIOS 111
  reboot, so the entry probably came with the clear key below.)
- **The fix:** `scripts/cryptsetup-bitlk.nix` skips the unknown entry, as cryptsetup already
  does for protectors it can't use. A wrong key still fails, because the VMK is
  AES-CCM authenticated, and the NTFS signature check above confirms the decryption.
- **C:'s protectors** are a recovery passphrase, TPM+PIN, and a **clear key**. The clear key
  means BitLocker protection is **suspended**, most likely by Windows for the BIOS 111
  update. cryptsetup then opens C: without asking for a password, and so can anyone with the
  disk. Check that Windows resumes it: `manage-bde -status C:` should say "Protection On".
- **The mapping doesn't survive a reboot.** Open C: again in each live-USB session.

**Mounting the share from the live USB (worked out on 2026-12-01).**
- **Call `mount.cifs` directly, not `mount -t cifs`.** `mount` looks for its helper only in
  fixed system directories, and doesn't find the one `nix shell` puts on PATH. It then hands
  the options straight to the kernel. The kernel can't resolve hostnames ("No route to host"),
  can't parse `uid=<name>`, and ignores `credentials=` and `PASSWD`. So it logs in with no
  user at all. A packet capture showed the kernel's NTLM login with user and domain `NULL`,
  next to `smbclient`'s `WORKGROUP\kumar`. The server accepts that anonymous session and then
  refuses it the share (`STATUS_ACCESS_DENIED` on TREE_CONNECT).
- **Mount `cephfs/kumar`, not the top level.** Only `kumar/` is Ank's, so `/mnt/ceph` is
  `kumar/` and the paths below drop that level. The `kumar` share (Home Directories) is the
  same directory.
- **No domain, `vers=` or `seal` is needed.** `smbclient -L //10.1.2.70 -A /root/.cephcred`
  (from `nixpkgs#samba`) is a quick check of the credentials, independent of the mount.
- **The credentials file** is on the live system's RAM disk and goes away at reboot.

Leave out the files Windows recreates, as DISM does by default. A `printf` rather than a
heredoc, because a pasted heredoc picks up leading spaces and its `EOF` no longer matches:
```
printf '%s\n' '[ExclusionList]' '\$ntfs.log' '\hiberfil.sys' '\pagefile.sys' '\swapfile.sys' '\System Volume Information' '\RECYCLER' '\$Recycle.Bin' '\Windows\CSC' > /root/wimcapture.ini
cat /root/wimcapture.ini   # nine lines, none indented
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
cd /mnt/ceph/curiosity
sgdisk --backup=gpt-nvme0n1.bin /dev/nvme0n1
sfdisk --dump /dev/nvme0n1 > partitions.sfdisk
for p in 1 2 4 5; do dd if=/dev/nvme0n1p$p bs=4M status=progress | zstd -T0 -10 > nvme0n1p$p.img.zst; done
sha256sum windows-c.wim gpt-nvme0n1.bin partitions.sfdisk nvme0n1p*.img.zst > SHA256SUMS
cryptsetup close winc
cd / && umount /mnt/ceph
```
Name the files in the `sha256sum` line; a `*` would also try to hash the `wsl-archive/` and
`anvesana-data/` folders.

**Done on 2026-12-01.** In `kumar/curiosity/`, all listed in `SHA256SUMS`:
- `windows-c.wim`: 43.4 GB, one image ("curiosity C: 2026-12-01"), with 296,393 files and
  63,497 directories. It holds 125.9 GB of data when restored, so a restore partition needs
  at least about 130 GB. `wimverify` passed: integrity table, metadata, and all 87 GiB of file
  data. `wiminfo` calls it "Windows 10 Pro" (the registry's product name; it is build 28000)
  and "x86" (wimlib doesn't recognise ARM64; the HAL is `ACPIARM64`). Neither matters for
  `wimapply` or DISM.
- `nvme0n1p5.img.zst` (`BIOS_RVY`): 25.8 GB, hardly compressed, as it is already-compressed
  images. `nvme0n1p4.img.zst` (WinRE): 971 MB. `nvme0n1p1.img.zst` (ESP): 13 MB, test-decoded to
  p1's 314,572,800 bytes. `nvme0n1p2.img.zst` (MSR): 4 KB.
- `gpt-nvme0n1.bin`, `partitions.sfdisk`.

The read-backs (`--check`, `wimverify`, `sha256sum`) each read the whole WIM again over Wi-Fi
and the SMB mount, and took as long as the upload. Over Wi-Fi, budget half a day for parts B
and C.

### Stage 1, part D: shrink Windows
**Target size:** Windows about **250 GB**; NixOS gets the remaining ~1.5 TB. After the
clean-up, C: uses only about 110–120 GB.

**Done on 2026-12-02: C: is 318 GiB, not 250.** The steps below were written before the
shrink; what actually happened:
- **BitLocker** is resumed: `manage-bde -status C:` says "Protection On", and the protectors
  are the recovery password and TPM+PIN only (the clear key is gone).
- **Finding what blocks the shrink.** Each `shrink querymax` logs Application event 259,
  which names the last unmovable file and its last cluster (× 4 KiB = how far into C: it
  sits). It can be read without elevation:
  `Get-WinEvent -FilterHashtable @{LogName='Application';Id=259} -MaxEvents 1 | fl Message`.
- **The blockers, in the order they came up** (querymax in MB):

  | Blocker | Where | Cleared by | querymax after |
  |---|---|---|---|
  | System Restore diff-area file `\System Volume Information\{27e04344-…}{3808876b-…}` | ~865 GB | deleting the 30/11 restore point and then the 20/11 one; the older point still needed the newer one's diff area, so deleting one alone changed nothing | 1,039,629 → 1,141,540 |
  | NTFS change journal `\$Extend\$UsnJrnl:$J` | ~765 GB | `fsutil usn deletejournal /d C:` | 1,284,459 |
  | `\pagefile.sys` (64 GB, not the intended 16 GB) | ~626 GB | removing the page-file setting and rebooting | — |
  | `\$Extend\$Deleted\…`: the journal recreated at boot and deleted again, still held open | ~690 GB | shrinking 1,219,186 MB first, then a reboot (NTFS empties `$Deleted` at mount) | 384,576 after the reboot |
  | `\$Mft` fragment | ~314 GiB | **not movable online**; this is the floor | 3,762 |

  - The diff-area file's first GUID isn't a shadow copy ID. It is a time-based UUID, and its
    timestamp (2026-11-30 15:38:57) matched the restore point made five minutes later.
  - In PowerShell, quote the ID: `vssadmin delete shadows /shadow="{…}"`.
  - Only today's (02/12 14:24) restore point is left, so [[ADR-0016]]'s check for a restore
    point made today still passes. System Restore stays on.
- **Shrunk in two goes:** 1,219,186 MB, then a reboot and 380,814 MB. The first target was
  wrong: diskpart's "MB" are MiB and C: was 1,880 GiB ≈ 1,925,000 MB, so a 1,600,000 MB
  shrink leaves 318 GiB. 250 GiB would have been about 1,669,000 MB.
- **Why not 250 GiB:** the last 68 GB is behind an MFT fragment that Windows can't move
  online. Moving it would need a third-party boot-time defragmenter, or deleting p3 and
  restoring `windows-c.wim` into a 250 GB partition (the Stage 2 procedure). Ank chose to
  keep 318 GiB.
- **The result:** p3 is 341,160,493,056 bytes (318 GiB, about 96 GiB used). The free space
  is 1,677,721,600,000 bytes (1.53 TiB), unallocated, between p3 and p4. The page file is
  back to a fixed 16 GB (`InitialSize`/`MaximumSize` must be passed as `[uint32]` to
  `New-CimInstance`).

The original steps:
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
     `boot.loader.efi.canTouchEfiVariables = true`.

   The filesystem, encryption (LUKS) and swap or hibernation are design choices for neusis,
   to settle before the install.
2. **The boot entry.** With `canTouchEfiVariables = true` the install registers the NixOS
   entry and puts it first in `BootOrder`; check with `efibootmgr -v`. systemd-boot finds
   Windows Boot Manager on the ESP by itself and lists it. If the entry is missing, add it by
   hand with `efibootmgr -c -d /dev/nvme0n1 -p 1 -L NixOS -l '\EFI\systemd\systemd-bootaa64.efi'`
   (the `bcdedit` route from Windows also works, but isn't needed).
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
     # the wim-tools shell and the mount from part B (plain nixpkgs#wimlib fails on aarch64), plus nixpkgs#ntfs3g
     mkfs.ntfs -f -L Windows /dev/nvme0n1pN
     wimapply /mnt/ceph/curiosity/windows-c.wim 1 /dev/nvme0n1pN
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
- [x] Test `efibootmgr` writes from the live USB: works on BIOS 111 (2026-12-01)
- [ ] Later, from the dual boot: speaker sweep, any missing Windows baselines (A1), noting the 2026-11-30 driver set
- [x] Run `cleanup-admin.ps1` elevated and reboot; `powercfg /h off`; shut down (A5–A7; done, reported 2026-12-01)
- [x] From the live USB: capture `windows-c.wim` to `kumar/curiosity/`, `wimverify`, image the small partitions, `SHA256SUMS` (B, C; 2026-12-01)
- [x] Shrink C: (D): 318 GiB, stopped by an MFT fragment; 1.53 TiB unallocated for NixOS. BitLocker "Protection On" again (2026-12-02)
- [x] Settle the install design in neusis (filesystem, LUKS, swap); new ADR superseding ADR-0014's no-install rule (neusis ADR-0024: btrfs subvolumes on LUKS2 with TPM2 + passphrase, zram with an empty `@swap` for later hibernation)
- [ ] Install NixOS with `canTouchEfiVariables = true`, check the boot entry, fix the clock (E) (installed 2026-12-02 by neusis docs/curiosity-install.md, boots through systemd-boot; Windows' `RealTimeIsUniversal` not confirmed from here)
