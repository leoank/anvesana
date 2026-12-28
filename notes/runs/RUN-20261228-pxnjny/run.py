#!/usr/bin/env python3
"""EXP-20261228-pxnjhh: what fio gets from curiosity's SSD through btrfs and LUKS, one request at a time as
the disk test does and many at a time as the published figures do, with and without waiting for each write
to be safe. As the desktop user, charger in, about 100 s, from the repo root:
  nix shell --inputs-from . nixpkgs#fio -c python3 notes/runs/RUN-20261228-pxnjny/run.py
Uses the disk test's directory without copy-on-write, and an ordinary one; removes its files."""
import json, os, pathlib, subprocess, time

here = pathlib.Path(os.environ.get("YAJNA_RUN_DIR") or pathlib.Path(__file__).parent)
nocow = pathlib.Path.home() / ".cache/anvesana/disk-test"      # made by RUN-20261227-m1fhdd/nocow-dir.py
cow = pathlib.Path.home() / ".cache/anvesana/disk-test-cow"
PP = ["gdbus", "call", "--system", "--dest", "org.freedesktop.UPower.PowerProfiles", "--object-path",
      "/org/freedesktop/UPower/PowerProfiles", "--method"]
IFACE = "org.freedesktop.UPower.PowerProfiles"


def profile(name=None):
    if name:
        subprocess.run(PP + ["org.freedesktop.DBus.Properties.Set", IFACE, "ActiveProfile", f"<'{name}'>"], check=True,
                       stdout=subprocess.DEVNULL)
        time.sleep(3)
    out = subprocess.run(PP + ["org.freedesktop.DBus.Properties.Get", IFACE, "ActiveProfile"], check=True,
                         capture_output=True, text=True).stdout
    return out.split("'")[1]


def fio(label, d, rw, bs, qd=1, jobs=1, sync=None, secs=4):
    cmd = ["fio", "--name=t", f"--filename={d}/fio.tmp", "--size=4g", f"--rw={rw}", f"--bs={bs}", f"--iodepth={qd}",
           f"--numjobs={jobs}", "--group_reporting", "--direct=1", "--ioengine=libaio", "--output-format=json"]
    cmd += [f"--sync={sync}"] if sync else []
    cmd += [f"--runtime={secs}", "--time_based", "--ramp_time=0.5"] if secs else ["--refill_buffers"]
    t0 = os.times()
    job = json.loads(subprocess.run(cmd, check=True, capture_output=True, text=True).stdout)["jobs"][0]
    s = job["write" if "write" in rw else "read"]
    r = {"test": label, "MB/s": s["bw_bytes"] / 1e6, "IOPS": s["iops"], "ms": s["clat_ns"]["mean"] / 1e6}
    print(f"{label:58} {r['MB/s']:8.0f} MB/s {r['IOPS']:9.0f} IOPS {r['ms']:8.3f} ms", flush=True)
    return r


rows, before = [], profile()
cow.mkdir(parents=True, exist_ok=True)
try:
    profile("performance")
    rows.append(fio("fill 4 GiB, 1M x32", nocow, "write", "1m", 32, secs=0))
    fio("fill 4 GiB, ordinary directory", cow, "write", "1m", 32, secs=0)
    for p in ("performance", "balanced"):
        profile(p)
        rows.append(fio(f"{p}: read 4M x1 (disk test)", nocow, "read", "4m"))
        rows.append(fio(f"{p}: read 1M x32", nocow, "read", "1m", 32))
        rows.append(fio(f"{p}: read 4K x1 (disk test)", nocow, "randread", "4k"))
    profile("performance")
    rows.append(fio("read 1M x32, 4 jobs", nocow, "read", "1m", 32, 4))
    rows.append(fio("read 1M x32, ordinary directory (checksums)", cow, "read", "1m", 32))
    rows.append(fio("read 4K x32, 8 jobs", nocow, "randread", "4k", 32, 8))
    rows.append(fio("write 4M x1, O_SYNC (disk test)", nocow, "write", "4m", sync="sync"))
    rows.append(fio("write 4M x1, no wait", nocow, "write", "4m"))
    rows.append(fio("write 1M x32, no wait", nocow, "write", "1m", 32))
    rows.append(fio("write 1M x32, no wait, ordinary directory", cow, "write", "1m", 32))
    rows.append(fio("write 4K x1, O_SYNC (disk test)", nocow, "randwrite", "4k", sync="sync"))
    rows.append(fio("write 4K x1, O_DSYNC", nocow, "randwrite", "4k", sync="dsync"))
    rows.append(fio("write 4K x1, no wait", nocow, "randwrite", "4k"))
    rows.append(fio("write 4K x32, 8 jobs, no wait", nocow, "randwrite", "4k", 32, 8))
finally:
    for d in (nocow, cow):
        (d / "fio.tmp").unlink(missing_ok=True)
    cow.rmdir()
    profile(before)
    print("power profile put back:", before)
(here / "results.json").write_text(json.dumps(rows, indent=1) + "\n")
