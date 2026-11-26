"""Latency plateaus per sweep (EXP-20261126-j579v6, second round). Each cache level is read
inside its plateau: L1 at half its size; a later level at 3/4 of its size when that is more
than twice the level before (else the geometric mean of the two); the next 8 MiB beyond the
last cache level (curiosity's SLC); and 1 GiB. Cycles use the core's clock from
RUN-20261126-jd1xjn (X925 3.994, A725 2.799 GHz; rogue from RUN-20261126-jd1ywq: P 3.61 GHz).
Published figures (Chips and Cheese, GB10) are printed beside curiosity's. Prints each curve
and one ===RESULT=== line."""
import json, math, pathlib, sys

out = pathlib.Path(sys.argv[1])
topo = json.loads((out / "topology.json").read_text())
cpus = {c["id"]: c for c in topo["cpus"]}
by_type = {c["core_type"]: c for c in topo["cpus"]}
GHZ = {"Cortex-X925": 3.994, "Cortex-A725": 2.799, "Performance": 3.61, "Efficiency": None}
PUBLISHED_NS = {"Cortex-X925": {"L1": 1.0, "L2": 3.0, "L3": 14.0, "SLC": 42.0},
                "Cortex-A725": {"L1": 1.43, "L2": 3.2, "L3": 21.0, "SLC": 47.0}}


def lat_at(points, size):
    for (s0, l0), (s1, l1) in zip(points, points[1:]):
        if s0 <= size <= s1:
            f = (math.log(size) - math.log(s0)) / (math.log(s1) - math.log(s0))
            return math.exp(math.log(l0) + f * (math.log(l1) - math.log(l0)))
    return points[-1][1] if size > points[-1][0] else points[0][1]


res = {}
for f in sorted(out.glob("lat-*.json")):
    d = json.loads(f.read_text())
    pts = [(p[0], p[1]) for p in d["points"]]
    pl = d["placement"]
    cpu = cpus[pl["cpu"]] if "cpu" in pl else by_type.get(
        "Performance" if pl.get("qos") == "user-interactive" else "Efficiency")
    levels = sorted({k["level"]: k["size_bytes"] for k in cpu["caches"] if k["kind"] in ("Data", "Unified")}.items())
    name = f.stem.removeprefix("lat-")
    ghz = GHZ.get(cpu["core_type"])
    pub = PUBLISHED_NS.get(cpu["core_type"], {})
    print(f"{name} ({cpu['core_type']}): " + " ".join(f"{p[0] >> 10}K:{p[1]:.1f}" for p in pts[::2]))
    prev = None
    samples = []
    for lvl, size in levels:
        if prev is None:
            at = size / 2
        elif size > 2 * prev:
            at = 0.75 * size
        else:
            at = math.sqrt(size * prev)
        samples.append((f"L{lvl}", at))
        prev = size
    samples.append(("SLC", prev + (8 << 20)))
    samples.append(("DRAM", 1 << 30))
    for label, at in samples:
        ns = lat_at(pts, at)
        res[f"{name}.{label}_ns"] = round(ns, 2)
        if ghz:
            res[f"{name}.{label}_cycles"] = round(ns * ghz, 1)
        note = f" (published {pub[label]} ns, {(ns - pub[label]) / pub[label] * 100:+.0f} %)" if label in pub else ""
        print(f"    {label:>4} at {at / 1024:9.0f} KiB: {ns:7.2f} ns" + (f" = {ns * ghz:6.1f} cycles" if ghz else "") + note)
print("===RESULT===", json.dumps(res))
