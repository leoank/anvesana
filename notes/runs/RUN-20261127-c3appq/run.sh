#!/usr/bin/env bash
# EXP-20261126-j57bhy on curiosity: the load queue, with filler loads into xzr (no rename
# register; RUN-20261127-2ksgew's loads into registers stopped at the integer register file,
# 165 on A725 and 247 on X925). probe rob, load filler, N 0 to 800 in steps of 8, on cpu0 and
# cpu10 (A725) and cpu5 and cpu15 (X925).
#   nix develop -c notes/runs/RUN-20261127-c3appq/run.sh
set -euo pipefail
here=$(cd "$(dirname "$0")" && pwd)
out=${YAJNA_RUN_DIR:-$here/out}
mkdir -p "$out"
cargo build --release -q -p anvesana-cli
B=$PWD/target/release/anvesana
for c in 0 10 5 15; do
  $B probe rob --cpu $c --mode jit --filler load --n 0:800:8 > "$out/load-cpu$c.json"
done
python3 -I - "$out" > "$out/analysis.txt" <<'PY'
import json, pathlib, sys
res = {}
for f in sorted(pathlib.Path(sys.argv[1]).glob("load-*.json")):
    pts = [(int(p[0]), p[1]) for p in json.loads(f.read_text())["points"]]
    lo = pts[0][1]
    edge = next((n for n, t in pts if t > 1.5 * lo), None)
    res[f"{f.stem}.edge"] = edge
    print(f"{f.stem}: edge {edge} (first N over 1.5 x the N=0 trip of {lo:.0f} ns): " + " ".join(f"{n}:{t:.0f}" for n, t in pts[::4]))
print("===RESULT===", json.dumps(res))
PY
cat "$out/analysis.txt"
