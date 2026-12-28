#!/usr/bin/env python3
"""EXP-20261228-pxnjhh: does data written a day ago read slower than data just written? Explains why the root
run, which read old blocks, got less than the run on fresh files. As the desktop user, charger in, about 75 s:
  nix shell --inputs-from . nixpkgs#fio -c python3 notes/runs/<this run>/run.py
Only reads the 120B model; writes a fresh 4 GiB file and removes it. Three rounds, alternating the files."""
import json, os, pathlib, statistics, subprocess, time

here = pathlib.Path(os.environ.get("YAJNA_RUN_DIR") or pathlib.Path(__file__).parent)
cache = pathlib.Path.home() / ".cache/anvesana"
old, new = cache / "models/gpt-oss-120b-MXFP4.gguf", cache / "disk-test/fio.tmp"
IFACE = "org.freedesktop.UPower.PowerProfiles"


def pp(method, *args):
    return subprocess.run(["gdbus", "call", "--system", "--dest", IFACE, "--object-path",
                           "/org/freedesktop/UPower/PowerProfiles", "--method",
                           f"org.freedesktop.DBus.Properties.{method}", IFACE, "ActiveProfile", *args],
                          check=True, capture_output=True, text=True).stdout


def fio(f, rw, bs, qd, *extra):
    cmd = ["fio", "--name=t", f"--filename={f}", "--size=4g", f"--rw={rw}", f"--bs={bs}", f"--iodepth={qd}",
           "--direct=1", "--ioengine=libaio", "--output-format=json", "--randrepeat=0", *extra]
    job = json.loads(subprocess.run(cmd, check=True, capture_output=True, text=True).stdout)["jobs"][0]
    return job["read"]


before, rows = pp("Get").split("'")[1], []
try:
    pp("Set", "<'performance'>")
    time.sleep(3)
    fio(new, "write", "1m", 32, "--refill_buffers", "--end_fsync=1")
    for rnd in range(3):
        for age, f in (("day-old", old), ("fresh", new)):
            for label, rw, bs, qd in (("4M x1", "read", "4m", 1), ("1M x32", "read", "1m", 32), ("4K x1", "randread", "4k", 1)):
                s = fio(f, rw, bs, qd, "--readonly", "--runtime=3", "--time_based", "--ramp_time=0.3",
                        f"--offset={rnd * 16 if f == old else 0}g")
                rows.append({"round": rnd, "file": age, "test": label, "MB/s": s["bw_bytes"] / 1e6, "IOPS": s["iops"]})
finally:
    new.unlink(missing_ok=True)
    pp("Set", f"<'{before}'>")
    print("power profile put back:", before)
for label in ("4M x1", "1M x32", "4K x1"):
    for age in ("day-old", "fresh"):
        k = "IOPS" if label == "4K x1" else "MB/s"
        v = [r[k] for r in rows if (r["test"], r["file"]) == (label, age)]
        print(f"{label:7} {age:8} median {statistics.median(v):7.0f} {k}  ({', '.join(f'{x:.0f}' for x in v)})")
(here / "results.json").write_text(json.dumps(rows, indent=1) + "\n")
