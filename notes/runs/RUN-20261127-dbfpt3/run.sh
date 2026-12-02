#!/usr/bin/env bash
# EXP-20261126-j57bhy plan step 3 (rest) on curiosity: `anvesana characterise ras direction`.
# - ras v2: cycles per call and return for nested calls to depth 1024 (RUN-20261127-d8b4n2 saw
#   no step by 128).
# - direction: cycles per conditional branch for 1, 4, 16, 64, 256 and 512 branches, each with
#   a random taken/not-taken pattern of length 2 to 4096.
# On cpu0/cpu10 (A725) and cpu5/cpu15 (X925).
#   nix develop -c notes/runs/RUN-20261127-dbfpt3/run.sh
set -euo pipefail
here=$(cd "$(dirname "$0")" && pwd)
out=${YAJNA_RUN_DIR:-$here/out}
mkdir -p "$out"
cargo build --release -q -p anvesana-cli
B=$PWD/target/release/anvesana
$B characterise ras direction --out "$out/record" 2> "$out/run.log"
python3 -I - "$out/record/characterise.json" > "$out/analysis.txt" <<'PY'
import json, sys
rec = json.load(open(sys.argv[1]))
res = {}
for t in rec["tests"]:
    print(f"== {t['name']}")
    for s in t["series"]:
        pts = [(int(p["x"]), p["y"]) for p in s["points"]]
        print(f"{s['chart'] or s['name']:<16} {s['name'] if s['chart'] else '':>13}: " + " ".join(f"{x}:{y:.1f}" for x, y in pts))
        key = f"{t['name']}.{(s['chart'] or s['name']).split(' ')[0]}.{s['name'].split(' ')[0] if s['chart'] else 'all'}"
        res[key + ".first"] = round(pts[0][1], 2)
        res[key + ".last"] = round(pts[-1][1], 2)
print("===RESULT===", json.dumps(res))
PY
cat "$out/analysis.txt"
