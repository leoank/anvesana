"""Summarises a clock run (EXP-20261126-j579d9): per placement the median add-chain clock and
its spread, against the OS's max frequency where it has one; the ramp's time to 98 % of its
final clock. Prints one ===RESULT=== line. Used by RUN-20261126-jd1xjn and -jd1ywq."""
import json, pathlib, statistics, sys

out = pathlib.Path(sys.argv[1])
topo = json.loads((out / "topology.json").read_text())
cpus = {c["id"]: c for c in topo["cpus"]}
timers = json.loads((out / "timers.json").read_text())
res = {"counter_mhz": timers["counter_hz"] / 1e6}
for t in timers["timers"]:
    res[f"{t['name'].lower()}_read_ns"] = round(t["per_read_ns"], 2)
    res[f"{t['name'].lower()}_granularity_ns"] = round(t["granularity_ns"], 2)

rows, groups = [], {}
for line in (out / "clock.jsonl").read_text().splitlines():
    d = json.loads(line)
    g = d["ghz"]
    med = statistics.median(g)
    spread = (max(g) - min(g)) / med * 100
    pl = d["placement"]
    if "cpu" in pl:
        c = cpus[pl["cpu"]]
        key = f"{c['core_type']}-cluster{c['cluster']}"
        ref = c["max_khz"] / 1e6 if c["max_khz"] else None
        label = f"cpu{pl['cpu']}"
    else:
        key = label = pl["qos"]
        ref = None
    err = (med - ref) / ref * 100 if ref else None
    rows.append((label, key, med, spread, ref, err))
    groups.setdefault(key, []).append(med)

print(f"{'where':>18} {'group':>28} {'GHz':>7} {'spread%':>8} {'sysfs':>6} {'err%':>6}")
for label, key, med, spread, ref, err in rows:
    print(f"{label:>18} {key:>28} {med:7.3f} {spread:8.2f} {ref or 0:6.3f} {err if err is not None else float('nan'):6.2f}")
for key, v in groups.items():
    res[f"ghz_{key}"] = round(statistics.median(v), 3)
res["max_spread_pct"] = round(max(r[3] for r in rows), 2)
errs = [abs(r[5]) for r in rows if r[5] is not None]
if errs:
    res["max_abs_err_vs_sysfs_pct"] = round(max(errs), 2)

for f in sorted(out.glob("ramp-*.json")):
    d = json.loads(f.read_text())
    s = d["slices"]
    final = statistics.median([g for _, g in s[-50:]])
    t98 = next((t for t, g in s if g >= 0.98 * final), None)
    name = f.stem.removeprefix("ramp-")
    res[f"ramp_ms_{name}"] = round(t98 * 1e3, 1) if t98 is not None else None
    res[f"ramp_first_ghz_{name}"] = round(s[0][1], 3)
    res[f"ramp_final_ghz_{name}"] = round(final, 3)
    print(f"ramp {name}: first slice {s[0][1]:.3f} GHz, final {final:.3f} GHz, 98 % after {res[f'ramp_ms_{name}']} ms")

print("===RESULT===", json.dumps(res))
