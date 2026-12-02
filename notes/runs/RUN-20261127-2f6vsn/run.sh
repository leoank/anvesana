#!/usr/bin/env bash
# EXP-20261126-j57bkq on curiosity: are curiosity's core-to-core latencies half GB10's
# (RUN-20261127-1zjsyw: 21-41 ns within a cluster, 84-111 across; GB10 50-60 and about 200)
# because our waiting thread pauses (spin_loop) between failed compare-and-swaps, while Chips
# and Cheese's retries at once? Same pairs, both forms, interleaved three times so drift shows.
#   nix develop -c notes/runs/RUN-20261127-2f6vsn/run.sh
set -euo pipefail
here=$(cd "$(dirname "$0")" && pwd)
out=${YAJNA_RUN_DIR:-$here/out}
mkdir -p "$out"
cargo build --release -q -p anvesana-cli
B=$PWD/target/release/anvesana
P=5:6,15:16,0:1,10:11,5:15,15:5,0:10,10:0,5:0
: > "$out/c2c.jsonl"
for i in 1 2 3; do
  $B probe c2c --pairs $P >> "$out/c2c.jsonl"
  $B probe c2c --pairs $P --no-pause >> "$out/c2c.jsonl"
done
python3 -I - "$out/c2c.jsonl" > "$out/analysis.txt" <<'PY'
import json, statistics, sys
rows = {}
for line in open(sys.argv[1]):
    d = json.loads(line)
    for p in d["pairs"]:
        rows.setdefault((p["from"], p["to"]), {}).setdefault(d["pause"], []).append(p["ns"])
res = {}
for (a, b), v in rows.items():
    pa, np_ = statistics.median(v[True]), statistics.median(v[False])
    res[f"{a}->{b}.pause_ns"], res[f"{a}->{b}.no_pause_ns"] = round(pa, 1), round(np_, 1)
    print(f"cpu{a:>2} -> cpu{b:<2}  pause {pa:6.1f} ns  no pause {np_:6.1f} ns  ratio {np_ / pa:4.2f}   runs {[round(x) for x in v[True]]} {[round(x) for x in v[False]]}")
print("===RESULT===", json.dumps(res))
PY
cat "$out/analysis.txt"
