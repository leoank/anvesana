#!/usr/bin/env bash
# EXP-20261126-j57bhy on curiosity: finishing the load queue after RUN-20261127-c8df6k.
# - A725 (cpu0, cpu10), and X925 for comparison (cpu5, cpu15): mixed-load fillers alternating
#   integer and FP destinations, N 0 to 800 in steps of 8. FP loads stopped at the A725's FP
#   register file (192); mixed loads need about 165 + 192 rename registers before that limit.
# - X925 (cpu5, cpu15): FP loads, N 352 to 384 in steps of 1, to pin the load-queue edge.
#   nix develop -c notes/runs/RUN-20261127-cgdqvt/run.sh
set -euo pipefail
here=$(cd "$(dirname "$0")" && pwd)
out=${YAJNA_RUN_DIR:-$here/out}
mkdir -p "$out"
cargo build --release -q -p anvesana-cli
B=$PWD/target/release/anvesana
for c in 0 10 5 15; do
  $B probe rob --cpu $c --mode jit --filler mixed-load --n 0:800:8 > "$out/mixed-load-cpu$c.json"
done
for c in 5 15; do
  $B probe rob --cpu $c --mode jit --filler fp-load --n 352:384:1 > "$out/fp-load-fine-cpu$c.json"
done
python3 -I - "$out" > "$out/analysis.txt" <<'PY'
import json, pathlib, sys
res = {}
for f in sorted(pathlib.Path(sys.argv[1]).glob("*.json")):
    pts = [(int(p[0]), p[1]) for p in json.loads(f.read_text())["points"]]
    lo = pts[0][1]
    edge = next((n for n, t in pts if t > 1.5 * lo), None)
    res[f"{f.stem}.edge"] = edge
    step = 4 if "fine" not in f.stem else 2
    print(f"{f.stem}: edge {edge} (first N over 1.5 x the first trip of {lo:.0f} ns): " + " ".join(f"{n}:{t:.0f}" for n, t in pts[::step]))
print("===RESULT===", json.dumps(res))
PY
cat "$out/analysis.txt"
