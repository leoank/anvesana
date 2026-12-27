# The two things the run needs, from rebelfleet's curiosity as deployed on 2026-12-26 (1a4649a):
#   nix build --impure -f build.nix system   the same system with the SSD shut down for s2idle
#   nix build --impure -f build.nix module   n1x-nvme-link.ko for its kernel
{ fleet ? "git+file:///home/ank/workspace/repos/leoank/rebelfleet/main?rev=1a4649af9a94381ef6ebf70c8093a9fb48caaf04" }:
let
  curiosity = (builtins.getFlake fleet).nixosConfigurations.curiosity.extendModules {
    modules = [
      {
        system.nixos.tags = [ "ssd-off-in-sleep" ];
        boot.kernelParams = [ "nvme.quirks=144d:a80a:simple_suspend" ]; # Samsung, 0000:01:00.0
      }
    ];
  };
  inherit (curiosity.config.boot.kernelPackages) kernel;
in
{
  system = curiosity.config.system.build.toplevel;
  module = curiosity.pkgs.stdenv.mkDerivation {
    pname = "n1x-nvme-link";
    version = kernel.version;
    src = ./module;
    nativeBuildInputs = kernel.moduleBuildDependencies;
    makeFlags = kernel.commonMakeFlags ++ [
      "-C"
      "${kernel.dev}/lib/modules/${kernel.modDirVersion}/build"
      "M=$(PWD)"
    ];
    buildFlags = [ "modules" ];
    installPhase = "install -D n1x-nvme-link.ko $out/n1x-nvme-link.ko";
  };
}
