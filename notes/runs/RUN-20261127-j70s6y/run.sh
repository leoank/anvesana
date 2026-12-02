#!/usr/bin/env bash
# EXP-20261126-j57awm plan steps 2-3 on curiosity: `anvesana characterise bandwidth-mt
# loaded-latency`. bandwidth-mt version 3 adds a copy pass (the 1:1 read/write mix the EXP
# predicts raises DRAM bandwidth); loaded-latency chases 256 MiB on each cluster's first X925
# while k other cores of the cluster stream reads.
#   nix develop -c notes/runs/RUN-20261127-j70s6y/run.sh
set -euo pipefail
here=$(cd "$(dirname "$0")" && pwd)
out=${YAJNA_RUN_DIR:-$here/out}
mkdir -p "$out"
cargo build --release -q -p anvesana-cli
B=$PWD/target/release/anvesana
$B characterise bandwidth-mt loaded-latency --out "$out/record" 2> "$out/run.log"
python3 -I - "$out/record/characterise.json" > "$out/analysis.txt" <<'PY'
import json, sys
rec = json.load(open(sys.argv[1]))
res = {}
for t in rec["tests"]:
    print(f"== {t['name']}")
    for s in t["series"]:
        pts = [(p["x"], p["y"]) for p in s["points"]]
        if t["name"] == "bandwidth-mt":
            last = pts[-1]
            res[f"{s['chart'].split(',')[0]}.{s['name']}.largest_GBps"] = round(last[1], 1)
            print(f"  {s['chart']:<40} {s['name']:<22} peak {max(y for _, y in pts):7.1f} GB/s, at {int(last[0]) >> 20} MiB {last[1]:6.1f} GB/s")
        else:
            print(f"  {s['chart']:<24} {s['name']:<16} " + " ".join(f"{int(x)}:{y:.1f}" for x, y in pts))
            res[f"{s['chart']}.{s['name']}"] = [round(y, 1) for _, y in pts]
print("===RESULT===", json.dumps(res))
PY
cat "$out/analysis.txt"
