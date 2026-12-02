#!/usr/bin/env bash
# EXP-20261202-rff1ca, end to end on curiosity: a short `bench run` (cpu only, 20 s) now logs
# with the Rust monitor and the profile's ignore_zones. Keeps run.json and telemetry.csv, and
# reads every thermal zone once a second meanwhile, so soc_temp_c can be checked against the
# hottest real zone.
#   nix develop -c notes/runs/RUN-20261202-rt3nm5/run.sh
set -euo pipefail
here=$(cd "$(dirname "$0")" && pwd)
out=${YAJNA_RUN_DIR:-$here/out}
mkdir -p "$out"
cargo build --release -q -p anvesana-cli
uv sync -q
store=$(mktemp -d)
( while [ ! -e "$store/.done" ]; do
    echo "$(date +%s.%N) $(cat /sys/class/thermal/thermal_zone*/temp | tr '\n' ' ')"; sleep 1
  done ) > "$out/zones.txt" &
z=$!
uv run --no-sync bench run --machine bbaum-pc-7 --only cpu --duration 20 --cooldown 0 --store "$store" > "$out/bench.log" 2>&1 || true
touch "$store/.done"; wait "$z"
d=$(dirname "$(find "$store" -name run.json | head -1)")
cp "$d/run.json" "$d/telemetry.csv" "$out/"
rm -rf "$store"
python3 - "$out" <<'PY' | tee "$out/check.txt"
import csv, json, sys
out = sys.argv[1]
r = json.load(open(f"{out}/run.json"))
print("status", r["status"], "| telemetry", r["settings"].get("telemetry"))
rows = list(csv.DictReader(open(f"{out}/telemetry.csv")))
print("rows", len(rows), "| phases", sorted({x["phase"] for x in rows}))
soc = [float(x["soc_temp_c"]) for x in rows if x["soc_temp_c"]]
good = []
for line in open(f"{out}/zones.txt"):
    v = [int(t) / 1000 for t in line.split()[1:]]
    good.append(max(t for i, t in enumerate(v) if i not in (1, 2)))
print(f"soc_temp_c {min(soc):.1f}..{max(soc):.1f} | hottest real zone {min(good):.1f}..{max(good):.1f}")
print("cpu_freq_mhz filled", sum(1 for x in rows if x["cpu_freq_mhz"]), "| gpu_power_w filled", sum(1 for x in rows if x["gpu_power_w"]))
print("phase_telemetry phases", sorted(r["phase_telemetry"]))
PY
