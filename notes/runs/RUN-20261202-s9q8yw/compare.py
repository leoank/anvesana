"""Pair each `anvesana monitor --once` sample (a 1 s window ending at its epoch stamp) with the
powermetrics block stamped the same second (or one second off, whichever agrees better), and
compare CPU and GPU power per phase. RUN-20261202-s9q8yw.
    python3 compare.py out/
"""
import collections, datetime as dt, re, statistics, sys

out = sys.argv[1]
blocks = {}
txt = open(f"{out}/powermetrics.txt").read()
for b in re.split(r"^\*\*\* Sampled system activity ", txt, flags=re.M)[1:]:
    t = dt.datetime.strptime(re.match(r"\((.*?)\)", b).group(1), "%a %b %d %H:%M:%S %Y %z").timestamp()
    cpu = re.search(r"^CPU Power: (\d+) mW", b, re.M)
    gpu = re.search(r"^GPU Power: (\d+) mW", b, re.M)
    blocks[int(t)] = {"cpu": int(cpu.group(1)) / 1e3, "gpu": int(gpu.group(1)) / 1e3}

ours = collections.defaultdict(dict)
for line in open(f"{out}/sampler.txt"):
    t, ph, rest = line.split(" ", 2)
    m = re.match(r'(\w+)\{([^}]*)\} (\S+)', rest)
    rail = dict(re.findall(r'(\w+)="([^"]*)"', m.group(2))).get("rail", "gpu")
    ours[(int(t), ph)][rail] = float(m.group(3))

for off in (0, -1, 1):
    pairs = [(ph, v, blocks[t + off]) for (t, ph), v in ours.items() if t + off in blocks and "cpu" in v]
    d = [abs(v["cpu"] - p["cpu"]) for _, v, p in pairs]
    print(f"offset {off:+d}: {len(pairs)} pairs, CPU median |d| {statistics.median(d):.2f} W")
off = min((0, -1, 1), key=lambda o: statistics.median(
    [abs(v["cpu"] - blocks[t + o]["cpu"]) for (t, _), v in ours.items() if t + o in blocks and "cpu" in v]))
print(f"\nby phase at offset {off:+d} (medians, W):")
print(f"{'phase':11} {'n':>3} {'cpu ours':>9} {'cpu pm':>8} {'ratio':>6} {'gpu ours':>9} {'gpu pm':>7}")
by = collections.defaultdict(list)
for (t, ph), v in sorted(ours.items()):
    if t + off in blocks and "cpu" in v:
        by[ph].append((v, blocks[t + off]))
for ph, xs in by.items():
    co = statistics.median(v["cpu"] for v, _ in xs); cp = statistics.median(p["cpu"] for _, p in xs)
    go = statistics.median(v.get("gpu", 0) for v, _ in xs); gp = statistics.median(p["gpu"] for _, p in xs)
    r = statistics.median(v["cpu"] / p["cpu"] for v, p in xs if p["cpu"] > 0)
    print(f"{ph:11} {len(xs):3} {co:9.2f} {cp:8.2f} {r:6.3f} {go:9.3f} {gp:7.3f}")
