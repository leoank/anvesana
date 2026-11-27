#!/usr/bin/env bash
# EXP-20261126-j57bhy on curiosity: on cpu15 (X925), `probe rob` steps cleanly near N=950
# (RUN-20261127-2dbty8) while `characterise ooo` gave a bent curve (RUN-20261127-1s17nb).
# The test differs in three ways: it frees each N's code (the address may be reused), carries
# the chases on across N, and probes the clock around each repeat. NOP sweep 0 to 1024 in steps
# of 16, 20 ms calls, each way alone and all together, plus the probe's own way as baseline.
#   nix develop -c notes/runs/RUN-20261127-2hsyz6/run.sh
set -euo pipefail
here=$(cd "$(dirname "$0")" && pwd)
out=${YAJNA_RUN_DIR:-$here/out}
mkdir -p "$out"
cargo build --release -q -p anvesana-cli
B=$PWD/target/release/anvesana
run() { $B probe rob --cpu 15 --mode jit --filler nop --n 0:1024:16 --min-ms 20 "$@"; }
run > "$out/baseline.json"
run --drop-code > "$out/drop-code.json"
run --carry > "$out/carry.json"
run --clock-check > "$out/clock-check.json"
run --drop-code --carry --clock-check > "$out/all.json"
python3 -I - "$out" > "$out/analysis.txt" <<'PY'
import json, pathlib, sys
res = {}
for name in ("baseline", "drop-code", "carry", "clock-check", "all"):
    d = json.loads((pathlib.Path(sys.argv[1]) / f"{name}.json").read_text())
    pts = [(int(p[0]), p[1]) for p in d["points"]]
    print(f"{name:>12}: " + " ".join(f"{n}:{t:.0f}" for n, t in pts[::2]))
    for n, t in pts:
        if n in (0, 32, 96, 256, 512, 768, 1024):
            res[f"{name}.n{n}_ns"] = round(t, 1)
print("===RESULT===", json.dumps(res))
PY
cat "$out/analysis.txt"
