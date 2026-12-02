#!/usr/bin/env bash
# EXP-20261127-jtq8tp on rogue (macOS), as an ordinary user:
# 1. IOReport and pmgr (examples/ioreport-probe.rs): every energy, CPU, GPU and PMP channel
#    over 2 s at idle and over 2 s with every CPU busy, and the pmgr frequency tables.
# 2. The HID temperature sensors' names in three separate processes, to check that the
#    numbering of repeated names is stable.
#   nix develop -c notes/runs/RUN-20261202-rjxknh/run.sh
set -euo pipefail
here=$(cd "$(dirname "$0")" && pwd)
out=${YAJNA_RUN_DIR:-$here/out}
mkdir -p "$out"
cargo build --release -q -p anvesana-monitor --example ioreport-probe
cargo build --release -q -p anvesana-cli
probe=./target/release/examples/ioreport-probe
"$probe" 2 > "$out/ioreport-idle.txt"
pids=()
for _ in $(seq "$(getconf _NPROCESSORS_ONLN)"); do yes > /dev/null & pids+=($!); done
sleep 2
"$probe" 2 > "$out/ioreport-load.txt"
kill "${pids[@]}"
for i in 1 2 3; do
  ./target/release/anvesana monitor --once | grep '^anvesana_temperature_celsius' | sed 's/ [^ ]*$//' > "$out/hid-sensors-$i.txt"
done
cmp "$out/hid-sensors-1.txt" "$out/hid-sensors-2.txt" && cmp "$out/hid-sensors-1.txt" "$out/hid-sensors-3.txt" && echo "sensor names identical in 3 processes: $(wc -l < "$out/hid-sensors-1.txt")"
head -3 "$out/ioreport-load.txt"
