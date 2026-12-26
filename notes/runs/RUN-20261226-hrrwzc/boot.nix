# What curiosity's system would have: an update that does not bring the desktop up is given two
# boots, then the menu goes back to the last system that did.
{ config, lib, pkgs, ... }:
{
  boot.loader.systemd-boot.bootCounting = {
    enable = true;
    tries = 2;
  };

  # systemd calls a boot good at boot-complete.target, which by itself says nothing of the screen.
  systemd.services.desktop-came-up = {
    description = "Check that this boot brought up the login screen on the NVIDIA driver";
    requiredBy = [ "boot-complete.target" ];
    before = [ "boot-complete.target" ];
    after = [ "display-manager.service" ];
    path = [ pkgs.coreutils pkgs.gnugrep pkgs.procps pkgs.systemd ];
    serviceConfig = {
      Type = "oneshot";
      RemainAfterExit = true;
    };
    script = lib.mkDefault (builtins.readFile ./desktop-came-up.sh);
  };

  # A new driver's libraries do not work with the old module still loaded, so it waits for a boot.
  system.switch.inhibitors.nvidia = lib.mkDefault config.hardware.nvidia.package.version;
}
