# NVIDIA's N1X kernel, as Ubuntu ships it: linux-nvidia-7.0 7.0.0-1022.23~24.04.1
# (Linux 7.0.14 + NVIDIA/NV-Kernels), built from Ubuntu's orig tarball and delta
# with Ubuntu's own config, plus one patch so ACPI table overrides from the
# initrd (the SSPM boot entry) stay inside one EFI memory descriptor.
#
# Same sources, hashes and patch as the ASUS ProArt P16 Arch build
# (github.com/pfeifferj/archlinuxarm-proart-p16 @ 3484cc0, MIT;
# 01-platform/kernel/payload/provenance/hardware/backports/acpi/build.sh).
#
# NixOS's kernel module re-applies `boot.kernelPatches`, `features` and `randstructSeed`
# through `.override`, so this function has to accept them.
{ lib, fetchurl, linuxManualConfig, removeReferencesTo
, kernelPatches ? [ ], randstructSeed ? "", features ? { }, ... }:

let
  orig = fetchurl {
    urls = [
      "https://ports.ubuntu.com/ubuntu-ports/pool/main/l/linux-nvidia-7.0/linux-nvidia-7.0_7.0.0.orig.tar.gz"
      "https://launchpad.net/ubuntu/+archive/primary/+files/linux-nvidia-7.0_7.0.0.orig.tar.gz"
    ];
    sha256 = "c6343795c8c7e4feff55f5b309365c8e0eaf49cd6abcb412e32315313f149536";
  };
  ubuntuDelta = fetchurl {
    urls = [
      "https://ports.ubuntu.com/ubuntu-ports/pool/main/l/linux-nvidia-7.0/linux-nvidia-7.0_7.0.0-1022.23~24.04.1.diff.gz"
      "https://launchpad.net/ubuntu/+archive/primary/+files/linux-nvidia-7.0_7.0.0-1022.23~24.04.1.diff.gz"
    ];
    sha256 = "6dbf6661592f7b6053253eea6b5411e21974627d9b76d4d3e105653c243d7718";
  };
in
(linuxManualConfig {
  version = "7.0.14-1022-nvidia";
  modDirVersion = "7.0.14";
  src = orig;
  # Ubuntu's config for 7.0.0-1022-nvidia (/boot/config-7.0.0-1022-nvidia from
  # linux-modules-7.0.0-1022-nvidia_7.0.0-1022.23~24.04.1_arm64.deb).
  configfile = ./kernel/config-7.0.0-1022-nvidia;
  allowImportFromDerivation = true;
  inherit randstructSeed;
  # What the config builds in, for NixOS's checks: systemd-boot (an installed NixOS) asserts
  # efiBootStub, and Ubuntu's config has CONFIG_EFI_STUB=y. Only passthru, so the kernel
  # derivation stays the same.
  features = { efiBootStub = true; } // features;
  kernelPatches = kernelPatches ++ [
    # The delta also adds debian/canonical-certs.pem, which the config names
    # as CONFIG_SYSTEM_TRUSTED_KEYS.
    { name = "ubuntu-linux-nvidia-7.0-1022.23"; patch = ubuntuDelta; }
    { name = "arm64-bound-acpi-override-allocation"; patch = ./patches/0001-arm64-bound-acpi-override-allocation.patch; }
    # The sensor hub's interrupt is EINT 190, which has no GPIO (MT8901: 209 EINTs, 182 GPIOs);
    # see nix/spi-hid/README.md.
    { name = "pinctrl-mediatek-eint-without-gpio"; patch = ./patches/0002-pinctrl-mediatek-eint-allow-EINTs-that-have-no-GPIO.patch; }
    # MSI's firmware reaches its EC over FF-A service 78b04d80-… (\_SB.WMIP), which NVIDIA's
    # driver does not list; requests pass only with nvidia_ffa_ec.oem_msi_ec=1 (set by the
    # desktop image's default entry). Without it the LPS0 Modern Standby calls fail and the
    # keyboard light stays on.
    { name = "nvidia-ffa-ec-msi-ec-service"; patch = ./patches/0003-nvidia-ffa-ec-optionally-serve-MSI-EC-service.patch; }
    # The sensor hub reports a powered-off sensor's interval as 0xffffffff until one is set;
    # the resulting -EINVAL became a ~49.7-day msleep in the accelerometer's runtime resume.
    { name = "iio-hid-sensor-trigger-poll-value"; patch = ./patches/0004-iio-hid-sensor-trigger-do-not-sleep-on-a-failed-poll-read.patch; }
    # NixOS 26.11's kernel headers (7.3) use __u128, which this tree's tools/ do not define
    # (upstream 10a47fb67340, in 7.3).
    { name = "tools-types-add-128-bit-integers"; patch = ./patches/0005-tools-linux-types.h-add-128-bit-integer-types.patch; }
  ];
}).overrideAttrs (old: {
  # NixOS 26.11 builds the kernel inside its `dev` output, and the image keeps the path of
  # init/main.c there: a reference cycle, which Nix refuses. Blank that store hash.
  nativeBuildInputs = old.nativeBuildInputs ++ [ removeReferencesTo ];
  postFixup = (old.postFixup or "") + ''
    remove-references-to -t $dev $out/Image
  '';
})
