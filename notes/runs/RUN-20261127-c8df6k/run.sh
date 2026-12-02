#!/usr/bin/env bash
# EXP-20261126-j57bhy on curiosity: the load queue with filler loads into FP registers (ldr d),
# which take FP rename registers (X925 447, A725 192 in RUN-20261127-2ksgew) instead of integer
# ones. Loads into xzr stopped at the integer-register edge (RUN-20261127-c3appq: A725 168,
# X925 248). probe rob, fp-load filler, N 0 to 800 in steps of 8, on cpu0, cpu10, cpu5, cpu15.
#   nix develop -c notes/runs/RUN-20261127-c8df6k/run.sh
set -euo pipefail
here=$(cd "$(dirname "$0")" && pwd)
out=${YAJNA_RUN_DIR:-$here/out}
mkdir -p "$out"
cargo build --release -q -p anvesana-cli
B=$PWD/target/release/anvesana
for c in 0 10 5 15; do
  $B probe rob --cpu $c --mode jit --filler fp-load --n 0:800:8 > "$out/fp-load-cpu$c.json"
done
python3 -I - "$out" > "$out/analysis.txt" <<'PY'
import json, pathlib, sys
res = {}
for f in sorted(pathlib.Path(sys.argv[1]).glob("fp-load-*.json")):
    pts = [(int(p[0]), p[1]) for p in json.loads(f.read_text())["points"]]
    lo = pts[0][1]
    edge = next((n for n, t in pts if t > 1.5 * lo), None)
    res[f"{f.stem}.edge"] = edge
    print(f"{f.stem}: edge {edge} (first N over 1.5 x the N=0 trip of {lo:.0f} ns): " + " ".join(f"{n}:{t:.0f}" for n, t in pts[::4]))
print("===RESULT===", json.dumps(res))
PY
cat "$out/analysis.txt"
