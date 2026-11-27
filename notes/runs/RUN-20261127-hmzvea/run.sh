#!/usr/bin/env bash
# EXP-20261126-j57bak on rogue: the E-core pass again, alone. In RUN-20261127-hd7dtp it started
# right after six minutes of P-core load, and the clamped E-cores ran near 1.0 GHz for the
# first two tests before reaching 2.4 GHz. Here it starts after 120 s idle; a clock probe in
# 1 s slices for 30 s comes first, to show the E-core clock at the start.
#   nix develop -c notes/runs/RUN-20261127-hmzvea/run.sh
set -euo pipefail
here=$(cd "$(dirname "$0")" && pwd)
out=${YAJNA_RUN_DIR:-$here/out}
mkdir -p "$out"
cargo build --release -q -p anvesana-cli
B=$PWD/target/release/anvesana
pmset -g batt | head -1 > "$out/power.txt"
sleep 120
taskpolicy -c background $B probe qos --qos background --threads 1 --seconds 30 --slice-ms 1000 > "$out/clock-start.json"
taskpolicy -c background $B characterise --target Efficiency \
  clock latency-base-pages bandwidth ooo tlb forwarding btb ras direction \
  --out "$out/e-cores" 2> "$out/e-cores.log"
python3 -I - "$out" > "$out/analysis.txt" <<'PY'
import json, pathlib, sys
out = pathlib.Path(sys.argv[1])
d = json.loads((out / "clock-start.json").read_text())
print("clock at start, 1 s slices:", " ".join(f"{g:.2f}" for _, g in d["slices"][0]))
rec = json.loads((out / "e-cores" / "characterise.json").read_text())
res = {}
for t in rec["tests"]:
    g = sorted(p["ghz"] for s in t["series"] for p in s["points"] if p.get("ghz"))
    kept = sum(p.get("kept", 0) for s in t["series"] for p in s["points"])
    dropped = sum(p.get("dropped", 0) for s in t["series"] for p in s["points"])
    line = f"{t['name']:<20} {t['seconds']:5.0f} s, kept {kept}, dropped {dropped}"
    if g:
        line += f", GHz p10 {g[len(g) // 10]:.2f} p50 {g[len(g) // 2]:.2f} p90 {g[9 * len(g) // 10]:.2f}"
        res[f"{t['name']}.ghz_p50"] = round(g[len(g) // 2], 3)
    print(line)
    for k, v in t["headline"].items():
        print(f"    {k}: {v:.3g}")
print("===RESULT===", json.dumps(res))
PY
cat "$out/analysis.txt"
