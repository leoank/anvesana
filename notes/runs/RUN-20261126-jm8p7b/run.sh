#!/usr/bin/env bash
# EXP-20261126-j579v6 on curiosity, after RUN-20261126-jd1z33 showed a correlation prefetcher
# learning the simple chain: latency against size with the long pattern (every 8-byte slot of
# every line, a fresh order per slot) on THP, against the simple pattern on THP, on cpu0, cpu5,
# cpu10, cpu15; asm kernel.
# From the repo root on curiosity: nix develop -c notes/runs/RUN-20261126-jm8p7b/run.sh
set -euo pipefail
here=$(cd "$(dirname "$0")" && pwd)
out=${YAJNA_RUN_DIR:-$here/out}
mkdir -p "$out"
cargo build --release -q -p anvesana-cli
B=$PWD/target/release/anvesana
$B topology > "$out/topology.json"
for c in 5 0 15 10; do for pat in long simple; do
  $B probe latency --cpu $c --pattern $pat --pages huge > "$out/lat-cpu$c-$pat.json"
done; done
python3 -I "$here/../RUN-20261126-jm8qfp/analyse_plateaus.py" "$out"
