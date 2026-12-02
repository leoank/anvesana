#!/usr/bin/env bash
# EXP-20261127-jtq8tp, NVML after the reboot: `anvesana monitor --once` as an ordinary user on this host
# (curiosity and rogue): every metric the Rust samplers read, and each sampler's time per sample.
#   nix develop -c notes/runs/RUN-20261202-rg5knd/run.sh
set -euo pipefail
here=$(cd "$(dirname "$0")" && pwd)
out=${YAJNA_RUN_DIR:-$here/out}
mkdir -p "$out"
cargo build --release -q -p anvesana-cli
h=$(hostname -s | tr A-Z a-z)
./target/release/anvesana monitor --once > "$out/$h-metrics.txt"
./target/release/anvesana monitor --once > /dev/null
./target/release/anvesana monitor --once | grep '^anvesana_sampler_duration' > "$out/$h-durations.txt"
grep -c '^anvesana_' "$out/$h-metrics.txt"
cat "$out/$h-durations.txt"
