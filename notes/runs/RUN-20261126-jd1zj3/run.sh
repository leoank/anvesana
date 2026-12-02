#!/usr/bin/env bash
# EXP-20261126-j5790q on rogue (macOS): 1, 4, 10 and 14 threads in the user-interactive and the
# background QoS class, 20 s each, the add-chain clock in 10 ms slices; slices above 3.2 GHz
# are counted as P-core slices (E-cores top out near 2.75 GHz).
# From the repo root: nix develop -c notes/runs/RUN-20261126-jd1zj3/run.sh
set -euo pipefail
here=$(cd "$(dirname "$0")" && pwd)
out=${YAJNA_RUN_DIR:-$here/out}
mkdir -p "$out"
cargo build --release -q -p anvesana-cli
B=$PWD/target/release/anvesana
$B topology > "$out/topology.json"
pmset -g batt | head -2 > "$out/power.txt"
for q in user-interactive background; do for n in 1 4 10 14; do
  $B probe qos --qos $q --threads $n --seconds 20 > "$out/qos-$q-$n.json"
  sleep 5
done; done
python3 -I - "$out" <<'PY'
import json, pathlib, statistics, sys
out = pathlib.Path(sys.argv[1]); res = {}
for f in sorted(out.glob("qos-*.json")):
    d = json.loads(f.read_text())
    g = [s[1] for t in d["slices"] for s in t]
    p = sum(x > 3.2 for x in g) / len(g)
    key = f"{d['qos']}_{d['threads']}"
    res[f"p_frac_{key}"] = round(p, 4)
    res[f"median_ghz_{key}"] = round(statistics.median(g), 3)
    print(f"{key:>22}: {len(g):6d} slices, P {p*100:6.2f} %, median {statistics.median(g):.3f} GHz, "
          f"min {min(g):.3f}, max {max(g):.3f}")
print("===RESULT===", json.dumps(res))
PY
