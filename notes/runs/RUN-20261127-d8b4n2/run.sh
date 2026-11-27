#!/usr/bin/env bash
# EXP-20261126-j57bhy plan step 3 (return stack) on curiosity: `anvesana characterise ras`,
# cycles per call and return against the depth of nested calls, 1 to 128, on cpu0/cpu10 (A725)
# and cpu5/cpu15 (X925). No published figure in the EXP; the step is the return-stack size.
#   nix develop -c notes/runs/RUN-20261127-d8b4n2/run.sh
set -euo pipefail
here=$(cd "$(dirname "$0")" && pwd)
out=${YAJNA_RUN_DIR:-$here/out}
mkdir -p "$out"
cargo build --release -q -p anvesana-cli
B=$PWD/target/release/anvesana
$B characterise ras --out "$out/record" 2> "$out/run.log"
python3 -I - "$out/record/characterise.json" > "$out/analysis.txt" <<'PY'
import json, sys
rec = json.load(open(sys.argv[1]))
t = next(t for t in rec["tests"] if t["name"] == "ras")
res = {}
for s in t["series"]:
    pts = [(int(p["x"]), p["y"]) for p in s["points"]]
    base = sorted(v for _, v in pts[2:12])[5]
    edge = next((d for d, v in pts if d > 2 and v > 2 * base), None)
    res[f"{s['name'].split(' ')[0]}.edge_depth"] = edge
    print(f"{s['name']}: {base:.2f} cycles per call and return below the edge; first depth over twice that: {edge}")
    print("    " + " ".join(f"{d}:{v:.1f}" for d, v in pts))
print("===RESULT===", json.dumps(res))
PY
cat "$out/analysis.txt"
