"""Summarises latency sweeps (EXP-20261126-j579v6). Per sweep: latency at the middle of each
cache level the topology reports and at 1 GiB, each level's edge (where the curve crosses
halfway, in log latency, between that level's plateau and the next), and the asm-vs-Rust and
base-vs-huge differences. Prints a table and one ===RESULT=== line.
Used by RUN-20261126-jd1z33 (curiosity) and -jd20ad (rogue)."""
import json, math, pathlib, sys

out = pathlib.Path(sys.argv[1])
topo = json.loads((out / "topology.json").read_text())
cpus = {c["id"]: c for c in topo["cpus"]}
by_type = {c["core_type"]: c for c in topo["cpus"]}


def lat_at(points, size):
    """Log-log interpolation of latency at `size`."""
    for (s0, l0), (s1, l1) in zip(points, points[1:]):
        if s0 <= size <= s1:
            f = (math.log(size) - math.log(s0)) / (math.log(s1) - math.log(s0))
            return math.exp(math.log(l0) + f * (math.log(l1) - math.log(l0)))
    return points[-1][1] if size > points[-1][0] else points[0][1]


def edge(points, lo_size, hi_size):
    """Size where latency crosses the log-midpoint of the plateaus at lo_size and hi_size."""
    target = math.sqrt(lat_at(points, lo_size) * lat_at(points, hi_size))
    for (s0, l0), (s1, l1) in zip(points, points[1:]):
        if s0 >= lo_size and l0 <= target < l1:
            f = (math.log(target) - math.log(l0)) / (math.log(l1) - math.log(l0))
            return math.exp(math.log(s0) + f * (math.log(s1) - math.log(s0)))
    return None


res, table = {}, []
sweeps = {}
for f in sorted(out.glob("lat-*.json")):
    d = json.loads(f.read_text())
    pts = [(p[0], p[1]) for p in d["points"]]
    pl = d["placement"]
    cpu = cpus[pl["cpu"]] if "cpu" in pl else by_type.get(
        "Performance" if pl.get("qos") == "user-interactive" else "Efficiency")
    data = sorted({k["level"]: k["size_bytes"] for k in cpu["caches"] if k["kind"] in ("Data", "Unified")}.items())
    name = f.stem.removeprefix("lat-")
    sweeps[name] = pts
    row = {"sweep": name, "core": cpu["core_type"], "huge_mib": (d.get("huge_bytes") or 0) / 2**20}
    for i, (lvl, size) in enumerate(data):
        row[f"L{lvl}_ns"] = lat_at(pts, size / 2)
        nxt = data[i + 1][1] / 2 if i + 1 < len(data) else 4 * size
        e = edge(pts, size / 2, nxt)
        row[f"L{lvl}_edge_KiB"] = e / 1024 if e else None
        row[f"L{lvl}_size_KiB"] = size / 1024
        if e:
            row[f"L{lvl}_edge_err_pct"] = (e - size) / size * 100
    row["at_32MiB_ns"] = lat_at(pts, 32 << 20)
    row["at_1GiB_ns"] = lat_at(pts, 1 << 30)
    table.append(row)
    for k, v in row.items():
        if isinstance(v, float) and k != "huge_mib":
            res[f"{name}.{k}"] = round(v, 2)
    res[f"{name}.huge_mib"] = round(row["huge_mib"], 1)

for row in table:
    print(" ".join(f"{k}={v:.2f}" if isinstance(v, float) else f"{k}={v}" for k, v in row.items()))

# asm against Rust, and base against huge pages, at the same sizes.
for name, pts in sweeps.items():
    if "-asm-" in name and not name.endswith("stride128"):
        other = sweeps.get(name.replace("-asm-", "-rust-"))
        if other:
            worst = max(abs(a[1] - b[1]) / a[1] * 100 for a, b in zip(pts, other))
            l1 = abs(pts[0][1] - other[0][1])
            res[f"{name}.rust_vs_asm_max_pct"] = round(worst, 2)
            res[f"{name}.rust_vs_asm_l1_ns"] = round(l1, 3)
            print(f"{name}: Rust vs asm worst {worst:.1f} %, at 4 KiB {l1:.3f} ns")
    if name.endswith("-base") and "-asm-" in name:
        huge = sweeps.get(name[: -len("base")] + "huge")
        if huge:
            for size in (256 << 10, 1 << 20, 4 << 20, 64 << 20, 1 << 30):
                b, h = lat_at(pts, size), lat_at(huge, size)
                res[f"{name}.huge_saves_ns_at_{size >> 10}KiB"] = round(b - h, 2)
            print(f"{name}: huge pages save " + ", ".join(
                f"{s >> 10} KiB {lat_at(pts, s) - lat_at(huge, s):.1f} ns" for s in (256 << 10, 1 << 20, 4 << 20, 64 << 20, 1 << 30)))
print("===RESULT===", json.dumps(res))
