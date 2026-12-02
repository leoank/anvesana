"""Pair two telemetry.csv files row by row (nearest timestamp, within 0.5 s) and print, per
column both fill, the paired count, each median, and the median and largest absolute
difference with the phase of the largest. EXP-20261202-rff1ca.

    python3 compare.py python.csv rust.csv
"""

import csv
import datetime as dt
import statistics
import sys


def load(path):
    with open(path, newline="") as f:
        rows = list(csv.DictReader(f))
    for r in rows:
        r["_t"] = dt.datetime.fromisoformat(r["timestamp_iso"]).timestamp()
    return rows


def num(v):
    try:
        return float(v)
    except (TypeError, ValueError):
        return None


a, b = load(sys.argv[1]), load(sys.argv[2])
pairs, j = [], 0
for r in a:
    while j + 1 < len(b) and abs(b[j + 1]["_t"] - r["_t"]) <= abs(b[j]["_t"] - r["_t"]):
        j += 1
    if b and abs(b[j]["_t"] - r["_t"]) <= 0.5:
        pairs.append((r, b[j]))

print(f"rows: python {len(a)}, rust {len(b)}, paired {len(pairs)}")
print(f"{'column':22} {'n':>4} {'python':>10} {'rust':>10} {'med |d|':>9} {'max |d|':>9}  phase of max")
skip = {"timestamp_iso", "elapsed_sec", "phase"}
for col in [c for c in a[0] if not c.startswith("_") and c not in skip]:
    xs = [(num(p[col]), num(q[col]), p["phase"]) for p, q in pairs]
    pa = [x for x, _, _ in xs if x is not None]
    qb = [y for _, y, _ in xs if y is not None]
    both = [(x, y, ph) for x, y, ph in xs if x is not None and y is not None]
    if not pa and not qb:
        continue
    fmt = lambda v: f"{statistics.median(v):10.2f}" if v else f"{'empty':>10}"
    if both:
        d = [(abs(x - y), ph) for x, y, ph in both]
        worst = max(d)
        print(f"{col:22} {len(both):4} {fmt(pa)} {fmt(qb)} {statistics.median(x for x, _ in d):9.2f} {worst[0]:9.2f}  {worst[1]}")
    else:
        print(f"{col:22} {0:4} {fmt(pa)} {fmt(qb)} {'-':>9} {'-':>9}")
print(f"phases: {' '.join(sorted({p['phase'] for p, _ in pairs}))}")
print(f"phase labels equal in {sum(p['phase'] == q['phase'] for p, q in pairs)}/{len(pairs)} pairs")
