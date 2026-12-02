"""TLB reach from a characterisation record (EXP-20261126-j57bhy). For each target: the base-page
curve, the huge-page (data only) curve, and their gap in ns and cycles (clock measured around
each point), with the page counts where the gap steps up by more than half a cycle over the
smallest counts' gap. Published (Chips and Cheese): X925 L1 DTLB 96, L2 TLB 2048 (+6 cycles);
A725 L1 DTLB 48, L2 TLB 1536 (+5 cycles). Prints one ===RESULT=== line."""
import json, sys

rec = json.load(open(sys.argv[1]))
t = next(t for t in rec["tests"] if t["name"] == "tlb")
cpus = {c["id"]: c for c in rec["topology"]["cpus"]}
by = {}
for s in t["series"]:
    kind = "huge" if "huge" in s["name"] else "base"
    by.setdefault(s["placement"]["cpu"], {})[kind] = {int(p["x"]): (p["y"], p.get("ghz")) for p in s["points"]}
res = {}
for cpu, d in sorted(by.items()):
    base, huge = d.get("base", {}), d.get("huge", {})
    print(f"cpu{cpu} {cpus[cpu]['core_type']}:")
    gaps = []
    for n in sorted(base):
        b, g = base[n]
        h = huge.get(n, (None, None))[0]
        gap = (b - h) if h is not None else None
        cyc = gap * g if gap is not None and g else None
        gaps.append((n, cyc))
        print(f"  {n:>6} pages: base {b:6.2f} ns" + (f", huge {h:6.2f} ns, gap {gap:6.2f} ns = {cyc:5.1f} cycles" if gap is not None and cyc is not None else ""))
    first = [c for _, c in gaps[:3] if c is not None]
    if first:
        floor = sum(first) / len(first)
        steps, last = [], floor
        for n, c in gaps:
            if c is not None and c > last + 0.5 and c > floor + 0.5:
                steps.append((n, round(c, 1)))
                last = c
        print(f"  gap steps (pages, cycles): {steps[:6]}")
        res[f"cpu{cpu}.gap_steps"] = steps[:6]
print("===RESULT===", json.dumps(res))
