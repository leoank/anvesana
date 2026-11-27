#!/usr/bin/env bash
# EXP-20261126-j57bhy plan step 4 on curiosity: store-to-load forwarding. `anvesana characterise
# forwarding`: a store at byte offset s and a load from offset l (0-15 in a 64-byte line), each
# store writing what the last load returned, in cycles per pair, for 8-byte loads and 4-byte loads
# from 8-byte stores, on cpu0/cpu10 (A725) and cpu5/cpu15 (X925). Published: A725 forwards an
# exact match in 5 cycles and otherwise takes 11; X925 has no zero-latency forwarding.
#   nix develop -c notes/runs/RUN-20261127-d5ajs6/run.sh
set -euo pipefail
here=$(cd "$(dirname "$0")" && pwd)
out=${YAJNA_RUN_DIR:-$here/out}
mkdir -p "$out"
cargo build --release -q -p anvesana-cli
B=$PWD/target/release/anvesana
$B characterise forwarding --out "$out/record" 2> "$out/run.log"
python3 -I - "$out/record/characterise.json" > "$out/analysis.txt" <<'PY'
import collections, json, sys
rec = json.load(open(sys.argv[1]))
t = next(t for t in rec["tests"] if t["name"] == "forwarding")
res = {}
for m in t["matrices"]:
    print(m["name"])
    for i, row in enumerate(m["values"]):
        print(f"  s={i:2d} " + " ".join(f"{v:5.1f}" if v is not None else "    -" for v in row))
    # Group cells by how the load sits against the store (8-byte store at s, load at l).
    w = 4 if "4-byte load" in m["name"] else 8
    groups = collections.defaultdict(list)
    for s, row in enumerate(m["values"]):
        for l, v in enumerate(row):
            if v is None:
                continue
            if l == s:
                g = "exact"
            elif s <= l and l + w <= s + 8:
                g = "inside"
            elif l + w <= s or l >= s + 8:
                g = "apart"
            else:
                g = "partial"
            groups[g].append(v)
    for g, vs in sorted(groups.items()):
        vs.sort()
        med = vs[len(vs) // 2]
        res[f"{m['name']}.{g}_cycles"] = round(med, 2)
        print(f"  {g:>8}: median {med:5.2f} cycles, range {vs[0]:5.2f}-{vs[-1]:5.2f} ({len(vs)} cells)")
print("===RESULT===", json.dumps(res))
PY
cat "$out/analysis.txt"
