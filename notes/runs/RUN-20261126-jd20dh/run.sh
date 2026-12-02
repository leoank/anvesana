#!/usr/bin/env bash
# EXP-20261126-j57a97 on rogue (macOS): the reorder-window test built in against generated at run
# time (MAP_JIT) in a user-interactive and a background thread; run-time sweeps (P N = 0..2048
# step 16, E N = 0..1024 step 8); and the cost of generating 1024 test functions at build time.
# From the repo root: nix develop -c notes/runs/RUN-20261126-jd20dh/run.sh
set -euo pipefail
here=$(cd "$(dirname "$0")" && pwd)
out=${YAJNA_RUN_DIR:-$here/out}
mkdir -p "$out"
cargo build --release -q -p anvesana-cli
B=$PWD/target/release/anvesana
$B topology > "$out/topology.json"
for q in user-interactive background; do for m in static jit; do
  $B probe rob --qos $q --mode $m --n 32,256,512 > "$out/rob-$q-$m.json"
done; done
$B probe rob --qos user-interactive --mode jit --n 0:2048:16 > "$out/sweep-user-interactive.json"
$B probe rob --qos background --mode jit --n 0:1024:8 > "$out/sweep-background.json"
python3 -I "$here/gen_static.py" "$out/gen" 1024
( cd "$out/gen" && /usr/bin/time -p cargo build --release -q 2> ../buildtime.txt )
ls -l "$out"/gen/target/release/*.rlib | awk '{print $5}' > "$out/rlib_bytes.txt"
rm -rf "$out/gen/target"
python3 -I "$here/analyse_rob.py" "$out"
