# Linux on N1X: what it takes (bbaum-pc-7)

MSI Prestige N16 Flip AI+, NVIDIA RTX Spark N1X (MediaTek MT8901 SoC + Blackwell GPU). Status as
of 2026-12-27: NixOS 26.11 installed beside Windows since 2026-12-02 (`nixosModules.n1x` and
`nixosModules.n1x-desktop`), kernel 7.0.14, NVIDIA 615.78.08, GNOME 51, BIOS G2621NMS.111.
Details: [bring-up log](n1x-bringup-log.md), [project page](../notes/README.md) (Lessons, Open
questions), experiments in `notes/experiments/`, daily logs in `notes/log/`, raw boot logs on the
SPARKDATA drive under `bootlogs/bbaum-pc-7/`.

## Boot and kernel
- Kernel: NVIDIA's Ubuntu `linux-nvidia-7.0` 7.0.14-1022 with its config (`nix/kernel.nix`), plus
  patches 0001 (ACPI override in one EFI descriptor), 0002 (EINTs without a GPIO), 0003 (MSI EC
  FF-A service), 0004 (hid-sensor power-on sleep), 0005 (`__u128` for NixOS 26.11's headers).
- The firmware hides SSPM (NVDA8400) and four other devices from `_OSI("Windows 2022")`; without
  SSPM the USB and I2C controllers do not probe. Boot with `acpi_osi="!Windows 2022"` or the SSPM
  DSDT override (vendor tables, not in git; never through Ventoy). Same results either way
  ([[EXP-20261104-ssfy1p]]).
- USB storage enumerates late (after power_wrap): mount data drives with `x-systemd.automount`.
- GPU memory carve-out is firmware-fixed and set in Windows' NVIDIA app: 96 GB reserved leaves
  Linux 30 GB, 64 GB leaves 61 GiB, 4 GB leaves 120 GiB ([[EXP-20261104-ssfv1c]]). Check it with
  `free -g` after a BIOS or Windows driver update: some time in November it went from 4 to 64 GB,
  and what changed it was not found.
- Trying a kernel or driver: `sudo try-system <built system>` starts it for one boot. A system that
  does not reach the login screen in two boots is left for the last one that did, and a new NVIDIA
  driver waits for a reboot. This is curiosity's configuration in rebelfleet, not this module's
  ([[EXP-20261226-hrrvc1]]).
- Driver 620 waits for a fix of its flip timeouts (open-gpu-kernel-modules #1361).

## Working
- GPU and display: nvidia open driver, nvidia-drm modeset, VA-API (nvidia-vaapi-driver). eDP OLED
  3840x2400 at 60/120 Hz with VRR; `n1x-display-power` picks 120 Hz on AC, 60 Hz on battery. Do
  not use `gdctl --persistent` (GNOME asks to keep the settings every time).
- External monitor over USB-C (Dell U3421WE): works. The kernel calls the connector `Unknown-N` and
  mutter `None-N`, so anything that looks for `DP-` names misses it. `n1x-mirror` mirrors the panel
  in a window ([[EXP-20261203-hq07fn]]).
- CPU: `cppc_cpufreq` in autonomous mode (`n1x-cppc-init`); tuned-ppd gives power-saver /
  balanced / performance through the energy-performance preference.
- Suspend: s2idle, ~1 s user space + 2.2-3.1 s kernel per cycle (slowest: RT1320 amps 0.5 s each
  on resume, GPU 0.4 s, NVMe 0.3 s). logind `HoldoffTimeoutSec=5s`. Nothing slow in the
  pre-suspend path.
- Suspend power: 0.34 W over a night, about 12 days from full ([[RUN-20261227-1rn4sh]]); Windows 0.29 W. The
  firmware leaves every PCIe link power state off, and a sleeping SSD's link then keeps the SoC
  half awake: 15 W, out of its deepest state twice a second. `n1x-nvme-link` allows L1.2 on that
  link, and `nvme.quirks` shuts the SSD down for the sleep, which the nvme driver stops doing by
  itself once a link state is on. With another SSD, set `n1x.ssd`. `n1x.s2idleSystemState = false`
  is the way back: about 6 W ([[EXP-20261226-sm9r30]], [[EXP-20261203-qedsce]]).
- A USB receiver can spoil the sleep too: a Logitech Bolt receiver (046d:c548) that may wake the
  laptop, once its mouse has been used, brings back the two exits a second (13-20 W). A udev rule in
  `nixosModules.n1x` takes that right away, so its mouse and keyboard no longer wake the laptop
  ([[RUN-20270101-r5krya]]). Other receivers are not tested; `journalctl -t n1x-sleep-log` says
  `BAD SLEEP` after such a sleep.
- After a sleep in the deepest state the firmware refuses every write to an EFI variable until a
  restart, with nothing in the kernel log: `bootctl set-oneshot` (so `try-system`), `systemctl reboot
  --firmware-setup` and BIOS updates started from Linux need a restart first. Removing a variable
  then fails with "Invalid argument", writing one with "Input/output error". The cause is not known.
- Keyboard light off in standby: the firmware's LPS0 `_DSM` calls (`n1x-lps0`, Linux makes them
  only on x86) reach MSI's EC over FF-A service 78b04d80, which NVIDIA's `nvidia_ffa_ec` does not
  list: patch 0003 + `nvidia_ffa_ec.oem_msi_ec=1`.
- Audio: SoundWire RT712 + two RT1320 amps with NVIDIA's UCM. Optional "Speakers (DSP)"
  filter-chain; it holds the speaker sink at 100 % while selected and restarts when a resume
  re-creates the sink (SoundWire bus clash).
- Input: keyboard (Fn + F8 backlight via EC), touchpad, ELAN9024 touchscreen + pen (needs the
  libwacom entry `i2c|04f3|4516`). Pen pressure feel: `n1x-pen` (GNOME `pressure-range` /
  `pressure-curve`).
- Tablet mode and auto-rotate: `n1x-tablet-mode` (`nixosModules.n1x-desktop`) makes
  SW_TABLET_MODE from the hinge angle (on above 200 degrees, off below 160) and passes the lid
  accelerometer to iio-sensor-proxy; with a libinput quirk tagging the I2C keyboard internal,
  tablet mode turns keyboard and touchpad off and the screen rotates. The lid switch stays open
  at 360 ([[RUN-20261117-t6mxjd]], [[RUN-20261118-020fpn]]). Runs as a service on the installed
  system; after a suspend it is not tested.
- Wi-Fi MT7925 (WPA2/WPA3, 802.1X), Bluetooth, cameras enumerate.
- Sensor hub (accelerometer x2, gyro, ambient light, two custom/hinge sensors): see below.

## Sensor hub
- `\_SB.SENH` (MSFW1111, HID over SPI on SPI3) is served by the SoC's sensor coprocessor SCP0
  (Cortex-M4, MediaTek FreeRTOS firmware, already running at boot). It needs nothing from
  Windows' nvSCP.sys ([[RUN-20261110-rgc7bg]], [[RUN-20261110-rs3p36]]).
- Out-of-tree spi-hid v4 (`nix/spi-hid/`, see its README) with fixes, each marked `anvesana`:
  interrupt is EINT 190, which has no GPIO (patch 0002 + `_CRS` lookup); `_RST` was never
  evaluated (`device_reset()` on the acpi_device) ([[RUN-20261110-sd3esk]]); the 2972-byte report
  descriptor exceeded the input-size check ([[RUN-20261110-t3crtm]]); GET_REPORT on input reports
  is sent as GET_INPUT_REPORT; remove the HID device before disabling the IRQ; an unanswered
  GET_INPUT_REPORT no longer resets the hub.
- The hub never answers GET_INPUT_REPORT, so `in_accel_*_raw` reads fail after ~6 s; read the
  sensors through the IIO buffer (as iio-sensor-proxy does) ([[RUN-20261113-0c43e2]]).
- A powered-off sensor reports its interval as 0xffffffff; stock hid-sensor-trigger turned that
  into a ~49.7-day sleep on every power-on (the "hang in rpm_resume"): kernel patch 0004
  ([[RUN-20261113-0c42vk]]).
- The accelerometers report only on a 0.02 g change, so on a desk iio-sensor-proxy got no first
  sample; a udev rule sets their hysteresis to 0 (`nixosModules.n1x`).
- Works through iio-sensor-proxy (streaming) ([[RUN-20261111-0sdjbf]]); with the three fixes
  above it has an orientation at boot on a desk, without hub resets ([[RUN-20261117-smx27c]]).
- Accelerometer 200073.36 is in the lid (the one iio-sensor-proxy uses), 200073.39 in the base
  (10 samples/s; reads 4 g, its raw unit is 0.0025 g against a descriptor saying 0.01 g). The
  hinge is along x; the hinge angle is `(180 + atan2(lid_y, lid_z) - atan2(base_y, base_z)) mod
  360`, within ~5° in laptop, flat, tent and tablet ([[RUN-20261117-sm7bfn]]). The custom
  sensors are not the hinge angle: 2000e1.40 sends [0, 113, 0, 0, 0, 0] in every posture,
  2000e1.41 nothing.

## Open
- GNOME's own mirror mode, which needs scaling in nvidia-drm ([[EXP-20261203-hmds0e]], parked).
- VP9 through nvidia-vaapi-driver decodes wrong on every inter frame; AV1 and H.264 are exact
  ([[EXP-20261209-s25qna]]).
- What custom sensor 2000e1.40's value 113 is.
- Pen strokes skip and need force (likely libinput's tip threshold; `sudo n1x-pen record` to
  check).
- `nvidia_drm vblank=1` stalls GNOME (kept as a boot entry to retest).
- After resume mutter used to restore fixed 120 Hz and `n1x-display-power` switched again; `/etc/xdg/monitors.xml` now stores the battery's mode (60 Hz VRR, HDR), so only AC still switches.
- Not tested yet: HDMI, camera capture, the microphones, the headphone jack, and tablet mode after a
  suspend ([[EXP-20261226-taxbtq]]).

## Windows side (dual boot)
- BitLocker is TPM+PIN: suspend it and keep the recovery key off the machine before changing
  Secure Boot or boot order (ADR-0016).
- NixOS' disk needs the TPM's PIN as well (PCR 7), with a passphrase and a recovery key as fallbacks.
  Secure Boot is off and stays off; the PIN is what stops another system from opening the disk.
