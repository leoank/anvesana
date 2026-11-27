#!/usr/bin/env bash
# EXP-20261126-j57bhy on curiosity: are the X925's odd window curves in RUN-20261127-1s17nb
# (two steps by N=96, trips above two misses, a drop back to one miss at N=512, repeating every
# ~512) page walks? NOP fillers, N 0 to 1600 in steps of 16, 256 MiB long-pattern chains on
# 4 KiB pages against THP, on cpu15 (X925) and cpu10 (A725, which stepped cleanly at 222).
#   nix develop -c notes/runs/RUN-20261127-2dbty8/run.sh
set -euo pipefail
here=$(cd "$(dirname "$0")" && pwd)
out=${YAJNA_RUN_DIR:-$here/out}
mkdir -p "$out"
cargo build --release -q -p anvesana-cli
B=$PWD/target/release/anvesana
for c in 15 10; do for pg in base huge; do
  $B probe rob --cpu $c --mode jit --filler nop --n 0:1600:16 --pages $pg > "$out/rob-cpu$c-$pg.json"
done; done
python3 -I - "$out" <<'PY'
import json, pathlib, sys
res = {}
for f in sorted(pathlib.Path(sys.argv[1]).glob("rob-*.json")):
    d = json.loads(f.read_text())
    pts = [(int(p[0]), p[1]) for p in d["points"]]
    print(f"{f.stem} (huge {d['huge_bytes']} B): " + " ".join(f"{n}:{t:.0f}" for n, t in pts[::2]))
    for n, t in pts:
        if n in (0, 64, 128, 256, 512, 768, 1024):
            res[f"{f.stem}.n{n}_ns"] = round(t, 1)
print("===RESULT===", json.dumps(res))
PY
