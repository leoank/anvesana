#!/usr/bin/env bash
# EXP-20261126-j579d9 on curiosity: timer costs, the add-chain clock on every CPU (20 repeats
# after a 200 ms warm-up) and the clock ramp from idle on an X925 and an A725.
# From the repo root on curiosity: nix develop -c notes/runs/RUN-20261126-jd1xjn/run.sh
set -euo pipefail
here=$(cd "$(dirname "$0")" && pwd)
out=${YAJNA_RUN_DIR:-$here/out}
mkdir -p "$out"
cargo build --release -q -p anvesana-cli
B=$PWD/target/release/anvesana
$B topology > "$out/topology.json"
$B probe timers > "$out/timers.json"
$B probe clock --all-cpus --repeats 20 > "$out/clock.jsonl"
for c in 5 15 0; do $B probe ramp --cpu $c > "$out/ramp-cpu$c.json"; done
python3 -I "$here/../RUN-20261126-jd1ywq/analyse_clock.py" "$out"
