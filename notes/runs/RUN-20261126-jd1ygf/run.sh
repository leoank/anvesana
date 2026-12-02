#!/usr/bin/env bash
# EXP-20261126-j579d9 on curiosity, as root: cycles counted by the PMU (perf_event_open,
# CPU_CYCLES on the core type's own PMU) over the add chain, on an A725 and an X925 of each
# cluster. Adds per cycle should be 1.0 and the PMU clock should equal the add-chain clock.
# Needs root (perf_event_paranoid=4): nix develop -c notes/runs/RUN-20261126-jd1ygf/run.sh
# asks for the sudo password once.
set -euo pipefail
here=$(cd "$(dirname "$0")" && pwd)
out=${YAJNA_RUN_DIR:-$here/out}
mkdir -p "$out"
cargo build --release -q -p anvesana-cli
B=$PWD/target/release/anvesana
$B topology > "$out/topology.json"
: > "$out/pmu.jsonl"
for c in 0 5 10 15; do sudo $B probe pmu-clock --cpu $c >> "$out/pmu.jsonl"; done
python3 -I - "$out" <<'PY'
import json, pathlib, statistics, sys
out = pathlib.Path(sys.argv[1]); res = {}
for line in (out / "pmu.jsonl").read_text().splitlines():
    d = json.loads(line); r = d["repeats"]
    for k in ("adds_per_cycle", "pmu_ghz", "chain_ghz"):
        res[f"{k}_cpu{d['cpu']}"] = round(statistics.median(x[k] for x in r), 4)
    print(d["cpu"], {k: res[f"{k}_cpu{d['cpu']}"] for k in ("adds_per_cycle", "pmu_ghz", "chain_ghz")})
print("===RESULT===", json.dumps(res))
PY
