# n1x-nvme-link: lets the SSD's PCIe link go to L1.2, so that the N1X reaches its deepest state in
# suspend-to-idle. See nix/n1x-nvme-link/n1x-nvme-link.c.
{ lib, stdenv, kernel }:

stdenv.mkDerivation {
  pname = "n1x-nvme-link";
  version = "0.1-${kernel.version}";
  src = ./n1x-nvme-link;

  nativeBuildInputs = kernel.moduleBuildDependencies;
  makeFlags = kernel.commonMakeFlags ++ [
    "-C" "${kernel.dev}/lib/modules/${kernel.modDirVersion}/build"
    "M=$(PWD)"
  ];
  buildFlags = [ "modules" ];
  # Kbuild's own install: it signs, which from NixOS 26.11 writes the .ko.cer each module needs.
  installTargets = [ "modules_install" ];
  installFlags = [ "INSTALL_MOD_PATH=${placeholder "out"}" "INSTALL_MOD_DIR=extra" ];

  meta = {
    description = "PCI-PM L1.2 for the SSD's link on NVIDIA N1X laptops";
    license = lib.licenses.gpl2Only;
    platforms = lib.platforms.linux;
  };
}
