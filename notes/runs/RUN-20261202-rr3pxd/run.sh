#!/usr/bin/env bash
# EXP-20261127-jtq8tp: the IOReport sampler against independent references on rogue, as an
# ordinary user. While `anvesana monitor --once` samples back to back, run in turn: idle 10 s;
# one thread of dependent adds at default QoS (lands on a P core) and at background QoS (an E
# core), each timed by `anvesana probe clock`; every CPU busy 10 s. The cluster clock while a
# probe runs should equal the probe's measured clock (a cluster shares one clock); CPU power
# should rise from idle to one thread to all cores.
#   nix develop -c notes/runs/RUN-20261202-rr3pxd/run.sh
set -euo pipefail
here=$(cd "$(dirname "$0")" && pwd)
out=${YAJNA_RUN_DIR:-$here/out}
mkdir -p "$out"
cargo build --release -q -p anvesana-cli
a=./target/release/anvesana
: > "$out/phase"
( while [ ! -e "$out/phase.stop" ]; do
    p=$(cat "$out/phase")
    "$a" monitor --once | grep -E '^anvesana_(power_watts|gpu_power_watts|cpu_frequency_hertz|gpu_utilization_ratio)' | sed "s/^/$p /"
  done ) > "$out/samples.txt" &
loop=$!
echo idle > "$out/phase"; sleep 10
echo p-clock > "$out/phase"; "$a" probe clock --repeats 10 --adds 3000000000 > "$out/p-clock.json"
echo e-clock > "$out/phase"; "$a" probe clock --qos background --repeats 10 --adds 2000000000 > "$out/e-clock.json"
echo all-cores > "$out/phase"
pids=()
for _ in $(seq "$(getconf _NPROCESSORS_ONLN)"); do yes > /dev/null & pids+=($!); done
sleep 10
kill "${pids[@]}"
echo idle-after > "$out/phase"; sleep 5
touch "$out/phase.stop"; wait "$loop"; rm -f "$out/phase" "$out/phase.stop"
python3 - "$out" <<'PY' | tee "$out/summary.txt"
import json, re, statistics, sys, collections
out = sys.argv[1]
v = collections.defaultdict(list)
for line in open(f"{out}/samples.txt"):
    ph, rest = line.split(" ", 1)
    m = re.match(r'(\w+)\{([^}]*)\} (\S+)', rest)
    lab = dict(re.findall(r'(\w+)="([^"]*)"', m.group(2)))
    key = m.group(1).replace("anvesana_", "") + ":" + (lab.get("rail") or lab.get("cluster") or "gpu")
    v[(ph, key)].append(float(m.group(3)))
for f in ("p-clock", "e-clock"):
    g = json.load(open(f"{out}/{f}.json"))["ghz"]
    print(f"{f} probe median {statistics.median(g):.3f} GHz (min {min(g):.3f}, max {max(g):.3f})")
for (ph, key), xs in sorted(v.items()):
    scale = 1e9 if "frequency" in key else 1
    print(f"{ph:11} {key:30} n={len(xs):2} median {statistics.median(xs)/scale:8.3f}")
PY
