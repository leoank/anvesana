#!/usr/bin/env bash
# EXP-20261126-j57awm on curiosity: `anvesana characterise` clock, latency (THP and 4 KiB
# pages), one-thread read/write/copy bandwidth and many-thread read bandwidth per cluster and
# for the whole machine, on cpu0/cpu10 (A725) and cpu5/cpu15 (X925). The record lands in out/record.
# Run from the repo root in the dev shell, on AC power, nothing else running:
#   nix develop -c notes/runs/RUN-20261127-1ddvet/run.sh
set -euo pipefail
here=$(cd "$(dirname "$0")" && pwd)
out=${YAJNA_RUN_DIR:-$here/out}
mkdir -p "$out"
cargo build --release -q -p anvesana-cli
B=$PWD/target/release/anvesana
# The power state the EXP asks for: platform profile (MSI mode), power source, THP setting.
{
  echo "platform_profile: $(cat /sys/firmware/acpi/platform_profile 2>/dev/null || echo unknown)"
  for s in /sys/class/power_supply/*; do [ -f "$s/online" ] && echo "$(basename "$s") online: $(cat "$s/online")"; done
  echo "thp: $(cat /sys/kernel/mm/transparent_hugepage/enabled)"
  echo "governors: $(cat /sys/devices/system/cpu/cpu*/cpufreq/scaling_governor | sort | uniq -c | tr '\n' ' ')"
} > "$out/power.txt"
$B characterise clock latency latency-base-pages bandwidth bandwidth-mt --out "$out/record" 2> "$out/run.log"
python3 -I "$here/analyse_memory.py" "$out/record/characterise.json" | tee "$out/analysis.txt"
