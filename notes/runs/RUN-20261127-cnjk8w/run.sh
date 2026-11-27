#!/usr/bin/env bash
# EXP-20261126-j57bhy plan step 2 on curiosity: TLB reach, method version 2 (random line per page). `anvesana characterise tlb`: a chase
# with one load per 4 KiB page (each at a random line), 20 to 16384 pages, 8 counts per
# doubling, on cpu0/cpu10 (A725) and cpu5/cpu15 (X925); the same layout on THP as the
# data-only baseline. Published: X925 L1 DTLB 96, L2 TLB 2048 (+6 cycles); A725 L1 DTLB 48,
# L2 TLB 1536 (+5 cycles).
#   nix develop -c notes/runs/RUN-20261127-cnjk8w/run.sh
set -euo pipefail
here=$(cd "$(dirname "$0")" && pwd)
out=${YAJNA_RUN_DIR:-$here/out}
mkdir -p "$out"
cargo build --release -q -p anvesana-cli
B=$PWD/target/release/anvesana
$B characterise tlb --out "$out/record" 2> "$out/run.log"
python3 -I "$here/../RUN-20261127-chjsk5/analyse_tlb.py" "$out/record/characterise.json" > "$out/analysis.txt"
cat "$out/analysis.txt"
