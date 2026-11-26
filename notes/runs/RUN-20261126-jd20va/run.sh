#!/usr/bin/env bash
# EXP-20261126-j57a97 on curiosity: the reorder-window test built in (N = 32, 256, 512) against
# the same code generated at run time, on cpu5 (X925) and cpu0 (A725); then run-time sweeps
# (X925 N = 0..1024 step 8, A725 N = 0..512 step 4) to see the window edge.
# From the repo root on curiosity: nix develop -c notes/runs/RUN-20261126-jd20va/run.sh
set -euo pipefail
here=$(cd "$(dirname "$0")" && pwd)
out=${YAJNA_RUN_DIR:-$here/out}
mkdir -p "$out"
cargo build --release -q -p anvesana-cli
B=$PWD/target/release/anvesana
$B topology > "$out/topology.json"
for c in 5 0; do for m in static jit; do
  $B probe rob --cpu $c --mode $m --n 32,256,512 > "$out/rob-cpu$c-$m.json"
done; done
$B probe rob --cpu 5 --mode jit --n 0:1024:8 > "$out/sweep-cpu5.json"
$B probe rob --cpu 0 --mode jit --n 0:512:4 > "$out/sweep-cpu0.json"
python3 -I "$here/../RUN-20261126-jd20dh/analyse_rob.py" "$out"
