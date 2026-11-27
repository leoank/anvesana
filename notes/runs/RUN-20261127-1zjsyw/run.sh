#!/usr/bin/env bash
# EXP-20261126-j57bkq on curiosity: `anvesana characterise c2c`, compare-and-swap ping-pong
# between every ordered pair of the 20 CPUs, 200 000 round trips x 5 repeats per cell after a 50 ms warm-up of both threads (method version 2), with the
# value at byte 0 and at byte 64 of its 256-byte block. The record lands in out/record.
# Run from the repo root in the dev shell, on AC power, nothing else running:
#   nix develop -c notes/runs/RUN-20261127-1zjsyw/run.sh
set -euo pipefail
here=$(cd "$(dirname "$0")" && pwd)
out=${YAJNA_RUN_DIR:-$here/out}
mkdir -p "$out"
cargo build --release -q -p anvesana-cli
B=$PWD/target/release/anvesana
$B characterise c2c --out "$out/record" 2> "$out/run.log"
python3 -I "$here/../RUN-20261127-1ddv2v/analyse_c2c.py" "$out/record/characterise.json" | tee "$out/analysis.txt"
