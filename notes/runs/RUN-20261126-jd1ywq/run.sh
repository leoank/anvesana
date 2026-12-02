#!/usr/bin/env bash
# EXP-20261126-j579d9 on rogue (macOS): timer costs, the add-chain clock in a user-interactive and
# a background thread (20 repeats after 200 ms), and the clock ramp from idle in each.
# From the repo root: nix develop -c notes/runs/RUN-20261126-jd1ywq/run.sh
set -euo pipefail
here=$(cd "$(dirname "$0")" && pwd)
out=${YAJNA_RUN_DIR:-$here/out}
mkdir -p "$out"
cargo build --release -q -p anvesana-cli
B=$PWD/target/release/anvesana
$B topology > "$out/topology.json"
$B probe timers > "$out/timers.json"
: > "$out/clock.jsonl"
for q in user-interactive background; do $B probe clock --qos $q --repeats 20 >> "$out/clock.jsonl"; done
for q in user-interactive background; do $B probe ramp --qos $q > "$out/ramp-$q.json"; done
python3 -I "$here/analyse_clock.py" "$out"
