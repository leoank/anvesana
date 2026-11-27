#!/usr/bin/env bash
# EXP-20261126-j57bhy on curiosity: `anvesana characterise ooo` method version 2 (code kept mapped), the reorder-window test with
# seven fillers (nop, independent int and FP adds, int and FP ops waiting on the load, L1 loads
# and stores) on cpu0/cpu10 (A725) and cpu5/cpu15 (X925); long-pattern chains over 256 MiB,
# filler counts in steps of 16 to 1600 (nop) or 800, then steps of 1 around each edge.
# Run from the repo root in the dev shell, on AC power, nothing else running:
#   nix develop -c notes/runs/RUN-20261127-2ksgew/run.sh
set -euo pipefail
here=$(cd "$(dirname "$0")" && pwd)
out=${YAJNA_RUN_DIR:-$here/out}
mkdir -p "$out"
cargo build --release -q -p anvesana-cli
B=$PWD/target/release/anvesana
$B characterise ooo --out "$out/record" 2> "$out/run.log"
python3 -I "$here/../RUN-20261127-1s17nb/analyse_ooo.py" "$out/record/characterise.json" | tee "$out/analysis.txt"
