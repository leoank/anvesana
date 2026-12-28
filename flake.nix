{
  description = "anvesana: node health benchmarks, CPU microarchitecture characterisation and monitoring, plus the NixOS live image for NVIDIA RTX Spark (N1X) laptops";

  inputs.nixpkgs.url = "github:NixOS/nixpkgs/nixos-26.05";

  outputs = { self, nixpkgs }: let
    # The Cargo workspace (ADR-0019) builds on every platform the fleet and its users run.
    systems = [ "aarch64-linux" "x86_64-linux" "aarch64-darwin" ];
    forAll = f: nixpkgs.lib.genAttrs systems (system: f nixpkgs.legacyPackages.${system});
    rustTools = pkgs: [ pkgs.cargo pkgs.rustc pkgs.clippy pkgs.rustfmt pkgs.rust-analyzer pkgs.maturin ];
  in nixpkgs.lib.recursiveUpdate {
    # nix build .#rtx-spark-live            (stock + osi boot entries)
    # ANVESANA_ACPI_OVERRIDE=$PWD/nix/local/acpi/acpi-override.cpio \
    #   nix build --impure .#rtx-spark-live (adds the sspm boot entry)
    nixosConfigurations.rtx-spark-live = nixpkgs.lib.nixosSystem {
      specialArgs.anvesanaSrc = self;
      modules = [ ./nix/live.nix ];
    };
    packages.aarch64-linux.rtx-spark-live = self.nixosConfigurations.rtx-spark-live.config.system.build.isoImage;

    # nix build .#rtx-spark-desktop         GNOME live image for daily-driver testing, with
    #   log collection to SPARKDATA (nix/desktop-live.nix); same ANVESANA_ACPI_OVERRIDE rule.
    # scripts/vm-test.sh boots it in QEMU and checks the collected logs.
    nixosConfigurations.rtx-spark-desktop = nixpkgs.lib.nixosSystem {
      specialArgs.anvesanaSrc = self;
      modules = [ ./nix/desktop-live.nix ];
    };
    packages.aarch64-linux.rtx-spark-desktop = self.nixosConfigurations.rtx-spark-desktop.config.system.build.isoImage;

    # Hardware support for an installed NixOS on an N1X laptop: kernel, NVIDIA
    # (display included), CPU frequency init, initrd modules, sleep policy.
    nixosModules.n1x = ./nix/n1x.nix;
    # The GNOME desktop parts tested on the live desktop image (refresh rate by power source,
    # power profiles, lid/suspend, LPS0 standby calls, pen screen, n1x-pen, speaker DSP); use
    # with `n1x` and a GNOME desktop. Findings: docs/n1x-linux.md.
    nixosModules.n1x-desktop = ./nix/n1x-desktop.nix;

    # nix develop: the suite on a NixOS host (`uv run bench setup`, then `uv run bench run`).
    # uv installs the extras' wheels (CUDA, TensorRT, CUTLASS) into .venv on Nix's Python; the
    # wheels' native libraries find the driver's libcuda and NVML in /run/opengl-driver/lib and
    # libstdc++ / zlib through LD_LIBRARY_PATH, so no nix-ld is needed. The stdenv's g++ builds
    # CUTLASS's profiler.
    # CUTLASS also runs pip's cmake, ninja and nvcc, generic Linux binaries NixOS will not start:
    # `anvesana-fhs -c "<command>"` runs a command in an FHS environment (bubblewrap) where they
    # do, with g++ as nvcc's host compiler. The suite runs there as a whole:
    #   nix develop -c anvesana-fhs -c "uv run bench run --machine bbaum-pc-7"
    devShells.aarch64-linux.default = let
      pkgs = nixpkgs.legacyPackages.aarch64-linux;
      fhs = pkgs.buildFHSEnv {
        name = "anvesana-fhs";
        targetPkgs = p: [ p.uv p.python312 p.gcc p.zlib p.stdenv.cc.cc.lib p.openssl ];  # openssl: llama-bench
        profile = ''
          export UV_PYTHON=${pkgs.python312}/bin/python3.12 UV_PYTHON_DOWNLOADS=never
          export LD_LIBRARY_PATH=/run/opengl-driver/lib
        '';
        runScript = "bash";
      };
    in pkgs.mkShell {
      packages = [ pkgs.uv pkgs.python312 fhs ] ++ rustTools pkgs;
      env = {
        UV_PYTHON = "${pkgs.python312}/bin/python3.12";
        UV_PYTHON_DOWNLOADS = "never";
        LD_LIBRARY_PATH = "/run/opengl-driver/lib:${pkgs.lib.makeLibraryPath [ pkgs.stdenv.cc.cc.lib pkgs.zlib ]}";
      };
    };
  } {
    # nix build .#anvesana: the `anvesana` CLI (crates/anvesana-cli). Other flakes use it
    # through `overlays.default` (pkgs.anvesana) or `packages.<system>.anvesana`; Rust projects
    # depend on the crates by git (docs/library.md).
    overlays.default = final: _prev: { anvesana = final.callPackage ./nix/anvesana.nix { }; };
    # services.anvesana-monitor (phase 9, ADR-0022): `anvesana monitor` serving /metrics.
    nixosModules.anvesana-monitor = import ./nix/monitor-nixos.nix self.packages;
    darwinModules.anvesana-monitor = import ./nix/monitor-darwin.nix self.packages;
    packages = forAll (pkgs: rec {
      anvesana = pkgs.callPackage ./nix/anvesana.nix { };
      default = anvesana;
    });

    # nix develop on macOS and x86_64 Linux: Rust and the Python side (uv). aarch64-linux keeps
    # the CUDA-ready shell above, with the same Rust tools.
    devShells = nixpkgs.lib.genAttrs [ "x86_64-linux" "aarch64-darwin" ] (system: let
      pkgs = nixpkgs.legacyPackages.${system};
    in {
      default = pkgs.mkShell {
        packages = [ pkgs.uv pkgs.python312 ] ++ rustTools pkgs;
        env = {
          UV_PYTHON = "${pkgs.python312}/bin/python3.12";
          UV_PYTHON_DOWNLOADS = "never";
        };
      };
    });
  };
}
