"""Memory curves from a characterisation record (EXP-20261126-j57awm). Every level is read
inside its plateau, as in RUN-20261126-jm8qfp/analyse_plateaus.py: L1 at half its size; a later
level at 3/4 of its size when that is more than twice the level before (else the geometric mean
of the two); 8 MiB past the last cache level (curiosity's SLC); and the largest size (DRAM).
Cycles and bytes per cycle use the clock measured around each point (ADR-0026). Chips and
Cheese's GB10 figures (the EXP's predictions) are printed beside each value. Prints each
curve's samples and one ===RESULT=== line."""
import json, math, sys

rec = json.load(open(sys.argv[1]))
cpus = {c["id"]: c for c in rec["topology"]["cpus"]}
tests = {t["name"]: t for t in rec["tests"]}
PUB_NS = {"Cortex-X925": {"L1": 1.0, "L2": 3.0, "L3": 14.0, "SLC": 42.0},
          "Cortex-A725": {"L1": 1.43, "L2": 3.2, "L3": 21.0, "SLC": 47.0}}
# One-core read: L1 in bytes per cycle, the rest in GB/s.
PUB_READ = {"Cortex-X925": {"L1": ("B/cycle", 64), "L3": ("GB/s", 90), "DRAM": ("GB/s", 38)},
            "Cortex-A725": {"L1": ("B/cycle", 48), "L3": ("GB/s", 55), "DRAM": ("GB/s", 26)}}


def at(points, size):
    """Log-log interpolation; returns (value, ghz of the nearer point)."""
    pts = [(p["x"], p["y"], p.get("ghz")) for p in points]
    for (s0, v0, g0), (s1, v1, g1) in zip(pts, pts[1:]):
        if s0 <= size <= s1:
            f = (math.log(size) - math.log(s0)) / (math.log(s1) - math.log(s0))
            return math.exp(math.log(v0) + f * (math.log(v1) - math.log(v0))), (g0 if f < 0.5 else g1)
    p = pts[-1] if size > pts[-1][0] else pts[0]
    return p[1], p[2]


def samples(cpu, largest):
    levels = sorted({k["level"]: k["size_bytes"] for k in cpu["caches"] if k["kind"] in ("Data", "Unified")}.items())
    out, prev = [], None
    for lvl, size in levels:
        out.append((f"L{lvl}", size / 2 if prev is None else 0.75 * size if size > 2 * prev else math.sqrt(size * prev)))
        prev = size
    out.append(("SLC", prev + (8 << 20)))
    out.append(("DRAM", largest))
    return out


def cmp(v, pub):
    return f" (GB10 {pub}, {(v - pub) / pub * 100:+.0f} %)"


res = {}
for name in ("latency", "latency-base-pages"):
    t = tests.get(name)
    if not t or t.get("unsupported"):
        continue
    print(f"== {name}")
    for s in t["series"]:
        cpu = cpus[s["placement"]["cpu"]]
        key = f"{name}.cpu{cpu['id']}"
        print(f"{s['name']}: " + " ".join(f"{int(p['x']) >> 10}K:{p['y']:.1f}" for p in s["points"][::2]))
        for label, size in samples(cpu, s["points"][-1]["x"]):
            ns, g = at(s["points"], size)
            res[f"{key}.{label}_ns"] = round(ns, 2)
            cyc = f" = {ns * g:6.1f} cycles" if g else ""
            if g:
                res[f"{key}.{label}_cycles"] = round(ns * g, 1)
            pub = PUB_NS.get(cpu["core_type"], {}).get(label)
            print(f"    {label:>4} at {size / 1024:9.0f} KiB: {ns:7.2f} ns{cyc}" + (cmp(ns, pub) if pub else ""))
        dropped = sum(p.get("dropped", 0) for p in s["points"])
        kept = sum(p.get("kept", 0) for p in s["points"])
        print(f"    repeats kept {kept}, dropped off-clock {dropped}")

t = tests.get("bandwidth")
if t:
    print("== bandwidth, one thread")
    for s in t["series"]:
        cpu = cpus[s["placement"]["cpu"]]
        key = f"bandwidth.{s['chart']}.cpu{cpu['id']}"
        print(f"{s['chart']} {s['name']}:")
        for label, size in samples(cpu, s["points"][-1]["x"]):
            gbs, g = at(s["points"], size)
            res[f"{key}.{label}_GBps"] = round(gbs, 1)
            bpc = gbs / g if g else None
            pub = PUB_READ.get(cpu["core_type"], {}).get(label) if s["chart"] == "read" else None
            note = ""
            if pub and pub[0] == "B/cycle" and bpc:
                note = cmp(bpc, pub[1])
            elif pub:
                note = cmp(gbs, pub[1])
            print(f"    {label:>4} at {size / 1024:9.0f} KiB: {gbs:7.1f} GB/s" + (f" = {bpc:5.1f} B/cycle" if bpc else "") + note)

t = tests.get("bandwidth-mt")
if t:
    print("== bandwidth, many threads (read)")
    for s in t["series"]:
        peak = max(p["y"] for p in s["points"])
        last = s["points"][-1]
        tag = "shared" if s["chart"].startswith("shared") else "private"
        res[f"bandwidth-mt.{tag}.{s['name']}.peak_GBps"] = round(peak, 1)
        res[f"bandwidth-mt.{tag}.{s['name']}.largest_GBps"] = round(last["y"], 1)
        print(f"{tag:>7} {s['name']}: peak {peak:7.1f} GB/s, at {int(last['x']) >> 20} MiB {last['y']:6.1f} GB/s")
print("===RESULT===", json.dumps(res))
