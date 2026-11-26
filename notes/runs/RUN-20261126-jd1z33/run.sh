#!/usr/bin/env bash
# EXP-20261126-j579v6 on curiosity: latency against size (4 KiB to 1 GiB, 4 points per octave,
# median of 5) on cpu0 (A725, cluster 0), cpu5 (X925, cluster 0), cpu10 (A725, cluster 1) and
# cpu15 (X925, cluster 1), with the asm and Rust kernels, on 4 KiB pages and on THP; plus a
# 128 B stride on cpu5 to see whether an adjacent-line prefetcher changes the DRAM figure.
# From the repo root on curiosity: nix develop -c notes/runs/RUN-20261126-jd1z33/run.sh
set -euo pipefail
here=$(cd "$(dirname "$0")" && pwd)
out=${YAJNA_RUN_DIR:-$here/out}
mkdir -p "$out"
cargo build --release -q -p anvesana-cli
B=$PWD/target/release/anvesana
$B topology > "$out/topology.json"
grep -H . /sys/kernel/mm/transparent_hugepage/enabled /sys/kernel/mm/transparent_hugepage/defrag > "$out/thp.txt"
for c in 5 0 15 10; do for k in asm rust; do for p in base huge; do
  $B probe latency --cpu $c --kernel $k --pages $p > "$out/lat-cpu$c-$k-$p.json"
done; done; done
$B probe latency --cpu 5 --kernel asm --pages base --stride 128 > "$out/lat-cpu5-asm-base-stride128.json"
python3 -I "$here/../RUN-20261126-jd20ad/analyse_latency.py" "$out"
