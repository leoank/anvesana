# nix build -f test.nix fallback trial
let
  lock = builtins.fromJSON (builtins.readFile ./nixpkgs.json);
  nixpkgs = builtins.fetchTree lock;
  pkgs = import nixpkgs { system = "aarch64-linux"; };
  common =
    { lib, pkgs, ... }:
    {
      imports = [ ./boot.nix ];
      virtualisation.useBootLoader = true;
      virtualisation.useEFIBoot = true;
      virtualisation.memorySize = 2048;
      boot.loader.timeout = 0;
      boot.loader.systemd-boot.enable = true;
      boot.loader.efi.canTouchEfiVariables = true;
      system.switch.enable = true;
      nix.enable = true;
      environment.etc."machine-id".text = "1234567890abcdef1234567890abcdef\n";
      # stands in for the login screen
      systemd.services.desktop-came-up.script = "test ! -e /etc/no-desktop";
      system.switch.inhibitors.nvidia = "615";
      # curiosity's ESP is at /efi and its menu at /boot; here both are /boot
      systemd.tmpfiles.rules = [ "L /efi - - - - /boot" ];
      environment.systemPackages = [
        (pkgs.writeShellScriptBin "try-system" (builtins.readFile ./try-system.sh))
      ];
    };
  hang =
    { ... }:
    {
      imports = [ common ];
      boot.initrd.systemd.services.hang = {
        wantedBy = [ "initrd.target" ];
        before = [ "sysroot.mount" ];
        unitConfig.DefaultDependencies = false;
        serviceConfig.Type = "oneshot";
        serviceConfig.TimeoutStartSec = "infinity";
        script = "while true; do echo STUCK-IN-INITRD > /dev/kmsg; sleep 2; done";
      };
    };
  noDesktop = { ... }: { imports = [ common ]; environment.etc."no-desktop".text = ""; };
  newDriver = { lib, ... }: { imports = [ common ]; system.switch.inhibitors.nvidia = lib.mkForce "620"; };

  mk =
    name: others: script:
    pkgs.testers.runNixOSTest {
      inherit name;
      globalTimeout = 400;
      nodes = {
        machine =
          { nodes, ... }:
          {
            imports = [ common ];
            system.extraDependencies = map (n: nodes.${n}.system.build.toplevel) (builtins.attrNames others);
          };
      }
      // others;
      testScript =
        { nodes, ... }:
        ''
          good = "${nodes.machine.system.build.toplevel}"
          ${builtins.concatStringsSep "\n" (
            map (n: ''${n} = "${nodes.${n}.system.build.toplevel}"'') (builtins.attrNames others)
          )}

          def running():
              machine.wait_for_unit("multi-user.target")
              return machine.succeed("readlink -f /run/current-system").strip()

          def expect(system, what):
              now = running()
              assert now == system, f"{what}: runs {now}, not {system}"
              print(f"CHECK ok: {what}")

          def entry(system):
              return machine.succeed(f"grep -l 'init={system}/init' /boot/loader/entries/*.conf").strip().split("/")[-1]

          def settled():
              machine.wait_until_succeeds("systemctl show desktop-came-up -p ActiveState --value | grep -E '^(active|failed)$'")
              machine.succeed("sleep 1")

          def deploy(system):
              # as comin does: its own profile, then the menu
              machine.succeed(f"mkdir -p /nix/var/nix/profiles/system-profiles; nix-env -p /nix/var/nix/profiles/system-profiles/comin --set {system}")
              machine.succeed(f"{system}/bin/switch-to-configuration boot; sync")

          def reboot():
              machine.shutdown()
              machine.start()

          def stuck():
              machine.wait_for_console_text("STUCK-IN-INITRD", timeout=60)
              machine.crash()

          machine.start()
          expect(good, "the first boot")
          settled()
          assert "+" not in entry(good), entry(good)
          print("CHECK ok: a good boot loses its counter")
          ${script}
        '';
    };
in
{
  fallback = mk "fallback" { inherit hang noDesktop; } ''
    deploy(hang)
    assert entry(hang).endswith("+2.conf"), entry(hang)
    reboot()
    stuck()
    machine.start()
    stuck()
    machine.start()
    expect(good, "after two boots that hang, the last good system by itself")
    print("entry", entry(hang))
    assert "+0-2" in entry(hang), entry(hang)
    deploy(hang)
    assert "+0-2" in entry(hang), entry(hang)
    reboot()
    expect(good, "deploying the same system again does not bring it back")

    deploy(noDesktop)
    reboot()
    expect(noDesktop, "the system without a desktop, first boot")
    settled()
    assert "+1-1" in entry(noDesktop), entry(noDesktop)
    print("CHECK ok: a boot without a desktop is not called good")
    reboot()
    expect(noDesktop, "the system without a desktop, second boot")
    settled()
    reboot()
    expect(good, "after two boots without a desktop, the last good system")
  '';

  trial = mk "trial" { inherit hang newDriver; } ''
    status, out = machine.execute(f"{newDriver}/bin/switch-to-configuration switch 2>&1")
    print(out)
    assert status != 0, "a new driver was switched to live"
    print("CHECK ok: a new driver is not switched to live")
    expect(good, "after the refused switch")

    print(machine.succeed(f"try-system {newDriver} 2>&1"))
    machine.succeed("sync")
    reboot()
    expect(newDriver, "the trial, once")
    machine.crash()
    machine.start()
    expect(good, "after a power cut in the trial, the default")

    print(machine.succeed(f"try-system {hang} 2>&1"))
    machine.succeed("sync")
    reboot()
    stuck()
    machine.start()
    expect(good, "after one hang of a trial, the default")

    print(machine.succeed("try-system drop 2>&1"))
    machine.fail(f"grep -l 'init={hang}/init' /boot/loader/entries/*.conf")
    reboot()
    expect(good, "after dropping the trial")
  '';
}
