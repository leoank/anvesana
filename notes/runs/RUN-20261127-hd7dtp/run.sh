#!/usr/bin/env bash
# EXP-20261126-j57bak plan step 2 on rogue (M3 Max): the whole suite, two records (ADR-0027).
# - P-cores: `anvesana characterise --target Performance`, every test (QoS user-interactive;
#   bandwidth-mt with its own thread groups).
# - E-cores: `taskpolicy -c background anvesana characterise --target Efficiency`, every
#   single-thread test (no bandwidth-mt: four clamped threads starve, RUN-20261127-hb7gaa).
# Run on AC power with nothing else busy:
#   nix develop -c notes/runs/RUN-20261127-hd7dtp/run.sh
set -euo pipefail
here=$(cd "$(dirname "$0")" && pwd)
out=${YAJNA_RUN_DIR:-$here/out}
mkdir -p "$out"
cargo build --release -q -p anvesana-cli
B=$PWD/target/release/anvesana
pmset -g batt | head -1 > "$out/power.txt"
$B characterise --target Performance --out "$out/p-cores" 2> "$out/p-cores.log"
taskpolicy -c background $B characterise --target Efficiency \
  clock latency latency-base-pages bandwidth c2c ooo tlb forwarding btb ras direction \
  --out "$out/e-cores" 2> "$out/e-cores.log"
python3 -I - "$out" > "$out/analysis.txt" <<'PY'
import json, pathlib, sys
out = pathlib.Path(sys.argv[1])
res = {}
for rec_dir in ("p-cores", "e-cores"):
    rec = json.loads((out / rec_dir / "characterise.json").read_text())
    print(f"== {rec_dir}: {rec['id']}")
    for t in rec["tests"]:
        if t.get("unsupported"):
            print(f"  {t['name']:<20} not run: {t['unsupported']}")
            continue
        kept = sum(p.get("kept", 0) for s in t["series"] for p in s["points"])
        dropped = sum(p.get("dropped", 0) for s in t["series"] for p in s["points"])
        print(f"  {t['name']:<20} {t['seconds']:5.0f} s, repeats kept {kept}, dropped {dropped}")
        for n in t.get("notes", []):
            print(f"      note: {n}")
        for k, v in t["headline"].items():
            print(f"      {k}: {v:.3g}")
            res[f"{rec_dir}.{t['name']}.{k}"] = round(v, 3)
print("===RESULT===", json.dumps(res))
PY
cat "$out/analysis.txt"
