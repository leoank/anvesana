#!/usr/bin/env bash
# EXP-20261127-jtq8tp: the IOReport power sampler against `powermetrics` (root), side by side
# on rogue, once a second through idle 20 s, every CPU busy 20 s, idle 15 s. Run it on a quiet
# machine (no builds, indexing or video); it asks for sudo once, for powermetrics only.
#   nix develop -c notes/runs/RUN-20261202-s9q8yw/run.sh
set -euo pipefail
here=$(cd "$(dirname "$0")" && pwd)
out=${YAJNA_RUN_DIR:-$here/out}
mkdir -p "$out"
cargo build --release -q -p anvesana-cli
a=./target/release/anvesana
sudo -v
: > "$out/phase"
sudo powermetrics --samplers cpu_power,gpu_power -i 1000 -n 58 > "$out/powermetrics.txt" 2>&1 &
pm=$!
( while kill -0 "$pm" 2>/dev/null; do
    p=$(cat "$out/phase")
    "$a" monitor --once | grep -E '^anvesana_(power_watts|gpu_power_watts)' | sed "s/^/$(date +%s) $p /"
  done ) > "$out/sampler.txt" &
loop=$!
echo idle > "$out/phase"; sleep 20
echo all-cores > "$out/phase"
pids=()
for _ in $(seq "$(getconf _NPROCESSORS_ONLN)"); do yes > /dev/null & pids+=($!); done
sleep 20
kill "${pids[@]}"
echo idle-after > "$out/phase"
wait "$pm" "$loop" || true
rm -f "$out/phase"
python3 - "$out" <<'PY' | tee "$out/summary.txt"
import re, statistics, sys, collections
out = sys.argv[1]
# powermetrics: one block per second; take CPU, GPU and ANE power per block, in order.
pm = collections.defaultdict(list)
for m in re.finditer(r"^(CPU|GPU|ANE) Power: (\d+) mW", open(f"{out}/powermetrics.txt").read(), re.M):
    pm[m.group(1).lower()].append(int(m.group(2)) / 1000)
s = collections.defaultdict(list)
for line in open(f"{out}/sampler.txt"):
    t, ph, rest = line.split(" ", 2)
    m = re.match(r'(\w+)\{([^}]*)\} (\S+)', rest)
    lab = dict(re.findall(r'(\w+)="([^"]*)"', m.group(2)))
    rail = lab.get("rail") or "gpu"
    s[(ph, rail)].append(float(m.group(3)))
print("powermetrics, all samples in order (W):")
for k, v in pm.items():
    print(f"  {k}: n={len(v)} first 20 s median {statistics.median(v[:20]):.2f}, "
          f"next 20 s median {statistics.median(v[20:40]):.2f}, last median {statistics.median(v[40:]):.2f}")
print("sampler by phase (W):")
for (ph, rail), v in sorted(s.items()):
    print(f"  {ph:10} {rail:5} n={len(v):2} median {statistics.median(v):.2f}")
PY
