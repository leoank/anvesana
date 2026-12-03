# services.anvesana-monitor for nix-darwin: `anvesana monitor` as a launchd daemon running as
# `nobody`, serving /metrics (ADR-0022). Temperatures come from the HID event system, which an
# unprivileged process can read (EXP-20261127-jtq8tp).
anvesanaPkgs:
{ config, lib, pkgs, ... }:
let
  cfg = config.services.anvesana-monitor;
in
{
  options.services.anvesana-monitor = {
    enable = lib.mkEnableOption "the anvesana monitoring daemon";
    package = lib.mkOption {
      type = lib.types.package;
      default = anvesanaPkgs.${pkgs.stdenv.hostPlatform.system}.anvesana;
      description = "The package providing `anvesana`.";
    };
    listen = lib.mkOption {
      type = lib.types.str;
      default = "0.0.0.0:9478";
      description = "Address and port to serve /metrics on.";
    };
    interval = lib.mkOption {
      type = lib.types.numbers.positive;
      default = 5;
      description = "Seconds between samples.";
    };
  };

  config = lib.mkIf cfg.enable {
    # launchd opens StandardErrorPath as the job's user, and `nobody` cannot create a file in
    # /var/log: the job then exits 78 (EX_CONFIG) before the program runs. Make the file and
    # give it to `nobody` before the daemons are loaded.
    system.activationScripts.extraActivation.text = ''
      touch /var/log/anvesana-monitor.log
      chown nobody /var/log/anvesana-monitor.log
      chmod 0644 /var/log/anvesana-monitor.log
    '';
    launchd.daemons.anvesana-monitor.serviceConfig = {
      ProgramArguments = [ (lib.getExe cfg.package) "monitor" "--listen" cfg.listen "--interval" (toString cfg.interval) ];
      UserName = "nobody";
      KeepAlive = true;
      RunAtLoad = true;
      StandardErrorPath = "/var/log/anvesana-monitor.log";
    };
  };
}
