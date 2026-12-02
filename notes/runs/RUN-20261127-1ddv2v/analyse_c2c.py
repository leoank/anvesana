"""Core-to-core latency blocks from a characterisation record (EXP-20261126-j57bkq). Groups
every ordered pair by (core type, cluster) of both ends and prints each block's median, min and
max one-way latency and its worst repeat spread, per line offset, beside GB10's figures (best
X925 pair in a cluster 50-60 ns, worst A725 pair across clusters about 240 ns). Prints one
===RESULT=== line."""
import json, statistics, sys

rec = json.load(open(sys.argv[1]))
cpus = {c["id"]: c for c in rec["topology"]["cpus"]}
t = next(t for t in rec["tests"] if t["name"] == "c2c")
res = {}


def tag(i):
    c = cpus[i]
    return f"{c['core_type'].removeprefix('Cortex-')} c{c['cluster']}"


for m in t["matrices"]:
    off = m["name"].rsplit(" ", 1)[-1]
    print(f"== {m['name']}")
    blocks = {}
    for i, a in enumerate(m["cpus"]):
        for j, b in enumerate(m["cpus"]):
            v = m["values"][i][j]
            if v is None:
                continue
            blocks.setdefault((tag(a), tag(b)), []).append((v, (m["spread"][i][j] or 0)))
    for (fa, fb), vs in sorted(blocks.items()):
        ns = [v for v, _ in vs]
        sp = max(s for _, s in vs)
        k = f"offset{off}.{fa}->{fb}".replace(" ", "_")
        res[k + ".median_ns"] = round(statistics.median(ns), 1)
        print(f"  {fa:>9} -> {fb:<9} median {statistics.median(ns):6.1f} ns  min {min(ns):6.1f}  max {max(ns):6.1f}  worst spread {sp * 100:4.1f} %  ({len(ns)} pairs)")
    allv = [v for row in m["values"] for v in row if v is not None]
    res[f"offset{off}.min_ns"] = round(min(allv), 1)
    res[f"offset{off}.max_ns"] = round(max(allv), 1)
    over = sum(1 for row in m["spread"] for s in row if s is not None and s > 0.05)
    res[f"offset{off}.cells_over_5pct"] = over
    print(f"  all: min {min(allv):.1f} ns, max {max(allv):.1f} ns; {over} of {len(allv)} cells spread over 5 %")
print("===RESULT===", json.dumps(res))
