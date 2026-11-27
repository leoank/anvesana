#!/usr/bin/env bash
# EXP-20261126-j57bhy plan step 3 (BTB) on curiosity: `anvesana characterise btb`, cycles per
# taken branch for chains of 2 to 32768 unconditional branches 4, 8, 16, 32 and 64 bytes apart,
# on cpu0/cpu10 (A725) and cpu5/cpu15 (X925). Published: X925 L1 BTB up to 2048 branches,
# slower levels to 16384; A725 L1 BTB 512, L2 BTB 8192.
#   nix develop -c notes/runs/RUN-20261127-d7d3tp/run.sh
set -euo pipefail
here=$(cd "$(dirname "$0")" && pwd)
out=${YAJNA_RUN_DIR:-$here/out}
mkdir -p "$out"
cargo build --release -q -p anvesana-cli
B=$PWD/target/release/anvesana
$B characterise btb --out "$out/record" 2> "$out/run.log"
python3 -I - "$out/record/characterise.json" > "$out/analysis.txt" <<'PY'
import json, sys
rec = json.load(open(sys.argv[1]))
t = next(t for t in rec["tests"] if t["name"] == "btb")
res = {}
for s in t["series"]:
    pts = [(int(p["x"]), p["y"]) for p in s["points"]]
    # Levels: the largest branch count still within 15 % of the cycles at each new plateau.
    steps, level = [], pts[0][1]
    for (n0, v0), (n1, v1) in zip(pts, pts[1:]):
        if v1 > 1.25 * level:
            steps.append((n0, round(level, 2)))
            level = v1
    steps.append((pts[-1][0], round(pts[-1][1], 2)))
    key = f"{s['chart'].split(' ')[0]}.{s['name'].replace(' ', '_')}"
    res[key] = steps
    print(f"{s['chart']:<16} {s['name']:>9}: last count at each level (branches, cycles/branch) {steps}")
    print("    " + " ".join(f"{n}:{v:.2f}" for n, v in pts))
print("===RESULT===", json.dumps(res))
PY
cat "$out/analysis.txt"
