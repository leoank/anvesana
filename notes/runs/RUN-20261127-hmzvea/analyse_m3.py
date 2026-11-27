"""M3 Max figures for EXP-20261126-j57bak from the P-core record of RUN-20261127-hd7dtp and
the E-core records of RUN-20261127-hd7dtp and RUN-20261127-hmzvea (per test, the E-core record
that kept more repeats). Only points with at least one repeat kept by the clock check are used;
figures are in cycles at the clock measured around each point. Prints the figures and one
===RESULT=== line. Usage: analyse_m3.py <hd7dtp out> <hmzvea out>"""
import json, math, pathlib, sys

hd, hm = pathlib.Path(sys.argv[1]), pathlib.Path(sys.argv[2])
p_rec = json.loads((hd / "p-cores" / "characterise.json").read_text())
e_recs = [json.loads((d / "e-cores" / "characterise.json").read_text()) for d in (hd, hm)]


def kept(t):
    return sum(p.get("kept", 0) for s in t["series"] for p in s["points"])


def test(rec, name):
    return next((t for t in rec["tests"] if t["name"] == name), None)


def e_test(name):
    ts = [t for t in (test(r, name) for r in e_recs) if t and not t.get("unsupported")]
    return max(ts, key=kept) if ts else None


def good(s):
    return [p for p in s["points"] if p.get("kept", 1) > 0]


def at(pts, x):
    """log-log interpolation of y at x."""
    pts = sorted((p["x"], p["y"]) for p in pts)
    for (x0, y0), (x1, y1) in zip(pts, pts[1:]):
        if x0 <= x <= x1:
            f = (math.log(x) - math.log(x0)) / (math.log(x1) - math.log(x0))
            return math.exp(math.log(y0) + f * (math.log(y1) - math.log(y0)))
    return None


res = {}
for core, get in (("P", lambda n: test(p_rec, n)), ("E", e_test)):
    print(f"== {core}-cores")
    t = get("latency-base-pages")
    if t:
        s = t["series"][0]
        pts = good(s)
        ghz = sorted(p["ghz"] for p in pts if p.get("ghz"))
        g = ghz[len(ghz) // 2]
        print(f"  latency ({len(pts)} of {len(s['points'])} sizes kept, median clock {g:.2f} GHz)")
        for label, size in (("L1 at 32K", 32 << 10), ("L2 at 2M", 2 << 20), ("SLC at 32M", 32 << 20), ("DRAM at 1G", 1 << 30)):
            v = at(pts, size)
            if v:
                p_near = min(pts, key=lambda p: abs(math.log(p["x"] / size)))
                cyc = v * (p_near.get("ghz") or g)
                res[f"{core}.latency.{label.split()[0]}_ns"] = round(v, 2)
                print(f"    {label:<11} {v:7.2f} ns = {cyc:6.1f} cycles")
    t = get("bandwidth")
    if t:
        for s in t["series"]:
            pts = good(s)
            if not pts:
                continue
            peak = max(pts, key=lambda p: p["y"])
            big = max(pts, key=lambda p: p["x"])
            bpc = peak["y"] / peak["ghz"] if peak.get("ghz") else float("nan")
            res[f"{core}.bandwidth.{s['chart']}.peak_GBps"] = round(peak["y"], 1)
            print(f"  {s['chart']:<12} peak {peak['y']:6.1f} GB/s = {bpc:5.1f} B/cycle at {int(peak['x']) >> 10} KiB; {big['y']:6.1f} GB/s at {int(big['x']) >> 20} MiB")
    t = get("forwarding")
    if t:
        for m in t["matrices"]:
            exact = [m["values"][i][i] for i in range(len(m["cpus"])) if m["values"][i][i]]
            other = sorted(v for i, r in enumerate(m["values"]) for j, v in enumerate(r) if v and i != j and abs(i - j) < 4)
            print(f"  forwarding {m['name'].split(': ')[1]}: exact {sorted(exact)[len(exact) // 2]:.2f} cycles, near-overlap median {other[len(other) // 2]:.2f}")
    t = get("ras")
    if t:
        pts = sorted((int(p["x"]), p["y"]) for p in good(t["series"][0]))
        base = sorted(v for _, v in pts[2:12])[5]
        edge = next((d for d, v in pts if d > 2 and v > 2.5 * base), None)
        res[f"{core}.ras.edge"] = edge
        print(f"  return stack: {base:.1f} cycles per call below the edge; first depth over 2.5x: {edge}")
    t = get("tlb")
    if t:
        pts = sorted((int(p["x"]), p["y"] * (p.get("ghz") or 0)) for p in good(t["series"][0]))
        print("  tlb (cycles per load): " + " ".join(f"{n}:{c:.1f}" for n, c in pts[::3]))
    t = get("btb")
    if t:
        for s in t["series"]:
            pts = sorted((int(p["x"]), p["y"]) for p in good(s))
            fast = max((n for n, c in pts if c < 1.3), default=None)
            print(f"  btb {s['name']:>9}: at or under 1.3 cycles per branch up to {fast} branches; " + " ".join(f"{n}:{c:.1f}" for n, c in pts[::2]))
    t = get("direction")
    if t:
        for s in t["series"]:
            pts = sorted((int(p["x"]), p["y"]) for p in good(s))
            print(f"  direction {s['name']:>12}: " + " ".join(f"{n}:{c:.1f}" for n, c in pts))
    t = get("ooo")
    if t:
        for k, v in t["headline"].items():
            print(f"  ooo {k.split(') ')[-1]}: {v:.0f} (kept {kept(t)} repeats in all)")
print("===RESULT===", json.dumps(res))
