#!/usr/bin/env python3
"""The same reads through a file (LUKS, btrfs without copy-on-write) on the balanced and performance
profiles, in turn, with the link's state read during each. No root: about a minute."""
import json, mmap, os, random, re, subprocess, threading, time

HERE = os.path.dirname(os.path.abspath(__file__))
DIR = os.path.expanduser("~/.cache/anvesana/disk-test")
F, GB = f"{DIR}/profiles.tmp", 1 << 30
PP = ["gdbus", "call", "--system", "--dest", "org.freedesktop.UPower.PowerProfiles", "--object-path",
      "/org/freedesktop/UPower/PowerProfiles", "--method"]
ARGS = ["org.freedesktop.UPower.PowerProfiles", "ActiveProfile"]


def profile(name=None):
    if name:
        subprocess.run([*PP, "org.freedesktop.DBus.Properties.Set", *ARGS, f'<"{name}">'], check=True, stdout=subprocess.DEVNULL)
    else:
        out = subprocess.run([*PP, "org.freedesktop.DBus.Properties.Get", *ARGS], check=True, capture_output=True, text=True)
        return re.search(r"'([a-z-]+)'", out.stdout)[1]


def cat(p):
    with open(p) as f:
        return f.read().strip()


def reads(size, threads, secs):
    counts, stop = [0] * threads, time.perf_counter() + secs

    def work(i):
        rng, buf = random.Random(time.time_ns() + i), mmap.mmap(-1, size)
        fd = os.open(F, os.O_RDONLY | os.O_DIRECT)
        while time.perf_counter() < stop:
            os.preadv(fd, [buf], rng.randrange(2 * GB // size) * size)
            counts[i] += 1
        os.close(fd)

    pool = [threading.Thread(target=work, args=(i,)) for i in range(threads)]
    [t.start() for t in pool]
    [t.join() for t in pool]
    return sum(counts) / secs


subprocess.run(["python3", f"{HERE}/../RUN-20261227-m1fhdd/nocow-dir.py", DIR], check=True)
before = profile()
rows = []
try:
    with open(F, "wb") as f:
        for _ in range(512):
            f.write(os.urandom(4 << 20))
        os.fsync(f.fileno())
    for name in ("balanced", "performance", "balanced", "performance"):
        profile(name)
        time.sleep(3)
        r = {"profile": name, "l1_aspm": cat("/sys/bus/pci/devices/0000:01:00.0/link/l1_aspm"),
             "policy": re.search(r"\[(\w+)\]", cat("/sys/module/pcie_aspm/parameters/policy"))[1]}
        q1 = reads(4096, 1, 3)
        r |= {"rand4k_qd1_ms": round(1000 / q1, 3), "rand4k_qd8_iops": round(reads(4096, 8, 3)), "read_4m_mb_s": round(reads(4 << 20, 1, 3) * 4.194304)}
        rows.append(r)
        print(r, flush=True)
finally:
    profile(before)
    if os.path.exists(F):
        os.remove(F)
with open(f"{HERE}/reads.txt", "w") as f:
    f.write("\n".join(map(json.dumps, rows)) + "\n")
