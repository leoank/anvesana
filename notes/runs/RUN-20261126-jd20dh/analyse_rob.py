"""Summarises reorder-window runs (EXP-20261126-j57a97): built-in against run-time generated
timings at the same N, emission cost, the edge of each sweep (first N whose time per iteration
passes halfway between the low and high plateaus) and, where present, the build-time cost of
1024 built-in functions. Prints one ===RESULT=== line. Used by RUN-20261126-jd20va and -jd20dh."""
import json, pathlib, statistics, sys

out = pathlib.Path(sys.argv[1])
res = {}
for f in sorted(out.glob("rob-*-static.json")):
    j = out / f.name.replace("-static", "-jit")
    s, g = json.loads(f.read_text()), json.loads(j.read_text())
    tag = f.stem.removeprefix("rob-").removesuffix("-static")
    for (n, ts, _), (_, tj, us) in zip(s["points"], g["points"]):
        d = (tj - ts) / ts * 100
        res[f"{tag}.n{n}.static_ns"] = round(ts, 2)
        res[f"{tag}.n{n}.jit_vs_static_pct"] = round(d, 2)
        res[f"{tag}.n{n}.emit_us"] = round(us, 1)
        print(f"{tag} N={n}: static {ts:.2f} ns, jit {tj:.2f} ns ({d:+.2f} %), emitted in {us:.1f} us")
for f in sorted(out.glob("sweep-*.json")):
    d = json.loads(f.read_text())
    pts = d["points"]
    lo = statistics.median(p[1] for p in pts[:5])
    hi = statistics.median(p[1] for p in pts[-5:])
    mid = (lo + hi) / 2
    n_edge = next((p[0] for p in pts if p[1] > mid), None)
    tag = f.stem.removeprefix("sweep-")
    res[f"{tag}.low_ns"], res[f"{tag}.high_ns"], res[f"{tag}.edge_n"] = round(lo, 1), round(hi, 1), n_edge
    # Two loads and 2N fillers per iteration: in-flight instructions at the edge ~ 2N + 2 - ...;
    # one load plus N fillers must fit, so the window is about N + 1 at the edge.
    print(f"{tag}: low {lo:.1f} ns, high {hi:.1f} ns, edge at N = {n_edge}")
bt = out / "buildtime.txt"
if bt.exists():
    real = next(float(l.split()[1]) for l in bt.read_text().splitlines() if l.startswith("real"))
    res["build_1024_s"] = real
    res["build_1024_rlib_mib"] = round(int((out / "rlib_bytes.txt").read_text().split()[0]) / 2**20, 2)
    print(f"1024 built-in functions: {real:.1f} s to build, rlib {res['build_1024_rlib_mib']} MiB")
print("===RESULT===", json.dumps(res))
