# HID over SPI transport (spi-hid v4, not yet in mainline) as an out-of-tree module for the
# N1X kernel: the sensor hub of bbaum-pc-7 sits behind it. See nix/spi-hid/README.md.
{ lib, stdenv, kernel }:

stdenv.mkDerivation {
  pname = "spi-hid";
  version = "v4-20260609-${kernel.version}";
  src = ./spi-hid;

  nativeBuildInputs = kernel.moduleBuildDependencies;
  # commonMakeFlags: toolchain and ARCH only (makeFlags carries O= and targets for the kernel build)
  makeFlags = kernel.commonMakeFlags ++ [
    "-C" "${kernel.dev}/lib/modules/${kernel.modDirVersion}/build"
    "M=$(PWD)"
    "CONFIG_SPI_HID_CORE=m"
    "CONFIG_SPI_HID_ACPI=m"
  ];
  buildFlags = [ "modules" ];
  # Kbuild's own install: it signs, which from NixOS 26.11 writes the .ko.cer each module needs.
  installTargets = [ "modules_install" ];
  installFlags = [ "INSTALL_MOD_PATH=${placeholder "out"}" "INSTALL_MOD_DIR=extra" ];

  meta = {
    description = "HID over SPI transport driver (spi-hid v4 series)";
    license = lib.licenses.gpl2Only;
    platforms = lib.platforms.linux;
  };
}
