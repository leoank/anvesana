#!/usr/bin/env bash
# EXP-20261126-j57awm on curiosity: is the A725's 32 B/cycle L1 read (RUN-20261127-1ddvet,
# GB10 48) set by the kernel's ldp q pairs? One-thread read with ldp q (read) against single
# ldr q (read-single), at 16, 32 and 48 KiB (inside the 64 KiB L1D), on cpu0 and cpu10 (A725)
# and cpu5 (X925, the control: it reads 64 B/cycle with pairs already).
#   nix develop -c notes/runs/RUN-20261127-210epq/run.sh
set -euo pipefail
here=$(cd "$(dirname "$0")" && pwd)
out=${YAJNA_RUN_DIR:-$here/out}
mkdir -p "$out"
cargo build --release -q -p anvesana-cli
B=$PWD/target/release/anvesana
: > "$out/l1.jsonl"
for c in 0 10 5; do for op in read read-single; do
  $B probe bandwidth --cpu $c --op $op --size 16384,32768,49152 >> "$out/l1.jsonl"
done; done
python3 -I - "$out/l1.jsonl" <<'PY'
import json, sys
res = {}
for line in open(sys.argv[1]):
    d = json.loads(line)
    for p in d["points"]:
        k = f"cpu{d['placement']['cpu']}.{d['op']}.{p['bytes'] >> 10}K_Bpc"
        res[k] = round(p["bytes_per_cycle"], 1)
        print(f"cpu{d['placement']['cpu']:<2} {d['op']:<11} {p['bytes'] >> 10:>3} KiB  {p['gbps']:6.1f} GB/s  {p['bytes_per_cycle']:5.1f} B/cycle  spread {p['spread'] * 100:.1f} %  kept {p['kept']}/{p['kept'] + p['dropped']}")
print("===RESULT===", json.dumps(res))
PY
