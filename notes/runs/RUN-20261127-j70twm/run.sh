#!/usr/bin/env bash
# EXP-20261127-j6k89f on curiosity: `anvesana characterise fetch instructions` on cpu0/cpu10
# (A725) and cpu5/cpu15 (X925): instruction bytes per cycle for NOP and add blocks from 1 KiB to
# 16 MiB, and latency and throughput of add, mul, fadd, fmul, fmadd and their vector forms.
#   nix develop -c notes/runs/RUN-20261127-j70twm/run.sh
set -euo pipefail
here=$(cd "$(dirname "$0")" && pwd)
out=${YAJNA_RUN_DIR:-$here/out}
mkdir -p "$out"
cargo build --release -q -p anvesana-cli
B=$PWD/target/release/anvesana
$B characterise fetch instructions --out "$out/record" 2> "$out/run.log"
python3 -I - "$out/record/characterise.json" > "$out/analysis.txt" <<'PY'
import json, sys
rec = json.load(open(sys.argv[1]))
res = {}
for t in rec["tests"]:
    print(f"== {t['name']}")
    if t["name"] == "fetch":
        for s in t["series"]:
            pts = [(int(p["x"]), p["y"]) for p in s["points"]]
            print(f"  {s['chart']:<16} {s['name']:<4} " + " ".join(f"{x >> 10}K:{y:.1f}" for x, y in pts))
    for k, v in t["headline"].items():
        res[f"{t['name']}.{k}"] = round(v, 3)
        print(f"  {k}: {v:.2f}")
print("===RESULT===", json.dumps(res))
PY
cat "$out/analysis.txt"
