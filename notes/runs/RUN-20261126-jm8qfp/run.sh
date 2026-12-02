#!/usr/bin/env bash
# EXP-20261126-j579v6 on rogue (macOS): the long pattern against the simple one, user-interactive
# and background threads, base pages (16 KiB), asm kernel; 128 B lines give 16 slots per line.
# From the repo root: nix develop -c notes/runs/RUN-20261126-jm8qfp/run.sh
set -euo pipefail
here=$(cd "$(dirname "$0")" && pwd)
out=${YAJNA_RUN_DIR:-$here/out}
mkdir -p "$out"
cargo build --release -q -p anvesana-cli
B=$PWD/target/release/anvesana
$B topology > "$out/topology.json"
for q in user-interactive background; do for pat in long simple; do
  $B probe latency --qos $q --pattern $pat > "$out/lat-$q-$pat.json"
done; done
python3 -I "$here/analyse_plateaus.py" "$out"
