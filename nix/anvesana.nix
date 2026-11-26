# The `anvesana` command-line tool from the Cargo workspace (ADR-0019). Only the Rust sources
# go into the build, so notebook or Python edits do not rebuild it.
{ lib, rustPlatform }:
let
  root = ../.;
in
rustPlatform.buildRustPackage {
  pname = "anvesana";
  version = (lib.importTOML ../Cargo.toml).workspace.package.version;
  src = lib.fileset.toSource {
    inherit root;
    fileset = lib.fileset.unions [ ../Cargo.toml ../Cargo.lock ../crates ];
  };
  cargoLock.lockFile = ../Cargo.lock;
  # anvesana-py needs a Python interpreter to build; the CLI does not use it.
  cargoBuildFlags = [ "-p" "anvesana-cli" ];
  cargoTestFlags = [ "--workspace" "--exclude" "anvesana-py" ];
  meta = {
    description = "Node health benchmarks, CPU microarchitecture characterisation and monitoring";
    mainProgram = "anvesana";
    platforms = lib.platforms.linux ++ lib.platforms.darwin;
  };
}
