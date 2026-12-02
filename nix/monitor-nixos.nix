# services.anvesana-monitor: `anvesana monitor` as a systemd service serving /metrics in the
# Prometheus format (ADR-0022), for vmagent on ghost001 to scrape (ADR-0028). It reads only
# what an unprivileged process can (EXP-20261127-jtq8tp), so it runs as a dynamic user with a
# read-only system; `video` lets NVML open /dev/nvidia*.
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
    ignoreZones = lib.mkOption {
      type = lib.types.listOf lib.types.str;
      default = [ ];
      example = [ "thermal_zone1" "thermal_zone2" ];
      description = "Thermal zones whose readings are not temperatures (`--ignore-zone`).";
    };
    openFirewall = lib.mkOption {
      type = lib.types.bool;
      default = false;
      description = "Open the port on every interface (keep it closed and allow the tailnet instead where possible).";
    };
  };

  config = lib.mkIf cfg.enable {
    systemd.services.anvesana-monitor = {
      description = "anvesana monitor: node telemetry on /metrics";
      wantedBy = [ "multi-user.target" ];
      after = [ "network.target" ];
      serviceConfig = {
        ExecStart = "${lib.getExe cfg.package} monitor --listen ${cfg.listen} --interval ${toString cfg.interval}${lib.concatMapStrings (z: " --ignore-zone ${z}") cfg.ignoreZones}";
        DynamicUser = true;
        SupplementaryGroups = [ "video" ];
        Restart = "always";
        RestartSec = 5;
        NoNewPrivileges = true;
        ProtectSystem = "strict";
        ProtectHome = true;
        PrivateTmp = true;
      };
    };
    networking.firewall.allowedTCPPorts = lib.mkIf cfg.openFirewall [
      (lib.toInt (lib.last (lib.splitString ":" cfg.listen)))
    ];
  };
}
