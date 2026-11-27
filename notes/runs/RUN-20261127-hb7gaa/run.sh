#!/usr/bin/env bash
# EXP-20261126-j57bak on rogue (M3 Max): can a whole process be held on the E-cores? A thread in
# QoS background ran on P-cores 99.5 % of the time (EXP-20261126-j5790q). Here the process is
# started under taskpolicy: -b (background), -c background (clamp) and -c utility, against no
# policy; each runs the clock probe in 10 ms slices for 10 s with 1 thread, then 4 threads.
# E-cores run near 2.7-2.8 GHz, P-cores 3.5-4.1, so each slice's clock says where it ran.
#   nix develop -c notes/runs/RUN-20261127-hb7gaa/run.sh
set -euo pipefail
here=$(cd "$(dirname "$0")" && pwd)
out=${YAJNA_RUN_DIR:-$here/out}
mkdir -p "$out"
cargo build --release -q -p anvesana-cli
B=$PWD/target/release/anvesana
for pol in none b clamp-background clamp-utility; do
  case $pol in
    none) pre=() ;;
    b) pre=(taskpolicy -b) ;;
    clamp-background) pre=(taskpolicy -c background) ;;
    clamp-utility) pre=(taskpolicy -c utility) ;;
  esac
  for th in 1 4; do
    "${pre[@]}" $B probe qos --qos user-interactive --threads $th --seconds 10 --slice-ms 10 > "$out/$pol-t$th.json"
  done
done
python3 -I - "$out" > "$out/analysis.txt" <<'PY'
import json, pathlib, statistics, sys
res = {}
for f in sorted(pathlib.Path(sys.argv[1]).glob("*.json")):
    d = json.loads(f.read_text())
    ghz = [g for th in d["slices"] for _, g in th]
    e = sum(1 for g in ghz if g < 3.1) / len(ghz)
    res[f.stem + ".e_share"] = round(e, 3)
    res[f.stem + ".median_ghz"] = round(statistics.median(ghz), 3)
    print(f"{f.stem:>22}: {len(ghz)} slices, median {statistics.median(ghz):.2f} GHz, {e * 100:5.1f} % below 3.1 GHz (E-core clock)")
print("===RESULT===", json.dumps(res))
PY
cat "$out/analysis.txt"
