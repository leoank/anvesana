#!/usr/bin/env bash
# EXP-20261126-j579v6 on rogue (macOS): latency against size (4 KiB to 1 GiB, 4 per octave,
# median of 5) with 128 B stride, asm and Rust kernels, in a user-interactive and a background
# thread; huge pages are attempted to record that macOS refuses them.
# From the repo root: nix develop -c notes/runs/RUN-20261126-jd20ad/run.sh
set -euo pipefail
here=$(cd "$(dirname "$0")" && pwd)
out=${YAJNA_RUN_DIR:-$here/out}
mkdir -p "$out"
cargo build --release -q -p anvesana-cli
B=$PWD/target/release/anvesana
$B topology > "$out/topology.json"
for q in user-interactive background; do for k in asm rust; do
  $B probe latency --qos $q --kernel $k --pages base > "$out/lat-$q-$k-base.json"
done; done
$B probe latency --qos user-interactive --pages huge --max 4194304 > "$out/huge-attempt.txt" 2>&1 || true
python3 -I "$here/analyse_latency.py" "$out"
