"""Out-of-order structure edges from a characterisation record (EXP-20261126-j57bhy), beside
Chips and Cheese's published X925 and A725 figures. The edge is anvesana's (rob::edge): the
largest rise between the medians of 3 points before and 3 after, then the first point past
its midpoint. A window edge at N fillers means the structure holds about N plus the load (and
for fp-dep the fmov that feeds it). Prints the edges, the times per trip around each, and one
===RESULT=== line."""
import json, sys

rec = json.load(open(sys.argv[1]))
cpus = {c["id"]: c for c in rec["topology"]["cpus"]}
t = next(t for t in rec["tests"] if t["name"] == "ooo")
# Published entries (C&C): X925 ROB "about 525 in practice"; A725 ROB 224; X925 integer
# schedulers 4 x 28, FP 3 x ~53; A725 FP schedulers 2 x 16 + ~23 non-scheduling.
PUB = {"Cortex-X925": {"nop": 525, "int-dep": 112, "fp-dep": 159},
       "Cortex-A725": {"nop": 224, "fp-dep": 55}}


def edge(pts, k=3):
    pts = sorted(pts)
    if len(pts) < 2 * k:
        return None
    med = lambda s: sorted(v for _, v in s)[len(s) // 2]
    best, at = None, 0
    for i in range(k, len(pts) - k + 1):
        rise = med(pts[i:i + k]) - med(pts[i - k:i])
        if best is None or rise > best:
            best, at = rise, i
    before, after = med(pts[at - k:at]), med(pts[at:at + k])
    if after - before <= 0.25 * before:
        return None
    mid = (before + after) / 2
    return next((x for x, v in pts[at - k:at + k] if v > mid), None)


res = {}
for s in t["series"]:
    filler = s["chart"].split(" ")[0]
    cpu = cpus[s["placement"]["cpu"]]
    pts = [(int(p["x"]), p["y"]) for p in s["points"]]
    e = edge(pts)
    key = f"cpu{cpu['id']}.{filler}"
    pub = PUB.get(cpu["core_type"], {}).get(filler)
    note = f"  (published {pub}, {(e - pub) / pub * 100:+.0f} %)" if pub and e else (f"  (published {pub})" if pub else "")
    lo = next((v for x, v in sorted(pts) if x >= 0), None)
    hi = sorted(pts)[-1][1]
    print(f"cpu{cpu['id']:<2} {cpu['core_type']:<12} {s['chart']:<40} edge {e if e is not None else '-':>5}  "
          f"trip {lo:.0f} ns at N=0, {hi:.0f} ns at N={sorted(pts)[-1][0]}{note}")
    if e is not None:
        res[key + ".edge"] = e
print("===RESULT===", json.dumps(res))
