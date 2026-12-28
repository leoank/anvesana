#!/usr/bin/env python3
"""EXP-20261228-pxnjhh: why writes to an ordinary directory are ten times slower than without copy-on-write:
compression, checksums, or O_DIRECT, which few programs use. About 60 s; the desktop user, charger in:
  nix shell --inputs-from . nixpkgs#fio -c python3 <this file>"""
import json, os, pathlib, subprocess, time

here = pathlib.Path(os.environ.get("YAJNA_RUN_DIR") or pathlib.Path(__file__).parent)
base = pathlib.Path.home() / ".cache/anvesana/disk-test-cow"
rows = []


def cpu():
    v = [int(x) for x in open("/proc/stat").readline().split()[1:9]]
    return sum(v) - v[3] - v[4]


PP = ["gdbus", "call", "--system", "--dest", "org.freedesktop.UPower.PowerProfiles", "--object-path",
      "/org/freedesktop/UPower/PowerProfiles", "--method"]
IFACE = "org.freedesktop.UPower.PowerProfiles"
subprocess_out = lambda a: subprocess.run(PP + a, check=True, capture_output=True, text=True).stdout


def profile(name=None):
    if name:
        subprocess_out(["org.freedesktop.DBus.Properties.Set", IFACE, "ActiveProfile", f"<'{name}'>"])
        time.sleep(3)
    return subprocess_out(["org.freedesktop.DBus.Properties.Get", IFACE, "ActiveProfile"]).split("'")[1]


def write(prof, comp, label, gib, args):
    d = base / comp
    f = d / "fio.tmp"
    c0, t0 = cpu(), time.time()
    j = json.loads(subprocess.run(["fio", "--name=t", f"--filename={f}", f"--size={gib}g", "--rw=write", "--bs=1m",
        "--ioengine=libaio", "--refill_buffers", "--output-format=json", *args], check=True, capture_output=True, text=True).stdout)
    dt = time.time() - t0
    r = {"profile": prof, "compression": comp, "how": label, "MB/s": gib * 2**30 / 1e6 / (j["jobs"][0]["write"]["runtime"] / 1e3),
         "cores": (cpu() - c0) / 100 / dt}
    rows.append(r)
    print(f"{prof:12} {comp:5} {label:26} {r['MB/s']:7.0f} MB/s {r['cores']:5.1f} cores", flush=True)
    f.unlink()


before = profile()
for comp in ("zstd", "none"):
    (base / comp).mkdir(parents=True)
os.setxattr(base / "none", "btrfs.compression", b"none")
try:
    for prof in ("performance", "balanced"):
        profile(prof)
        for comp in ("zstd", "none"):
            write(prof, comp, "O_DIRECT, 1M x32", 1, ["--direct=1", "--iodepth=32"])
            for _ in range(2):
                write(prof, comp, "cached, saved at the end", 4, ["--direct=0", "--end_fsync=1"])
finally:
    for comp in ("zstd", "none"):
        (base / comp / "fio.tmp").unlink(missing_ok=True)
        (base / comp).rmdir()
    base.rmdir()
    print("power profile put back:", profile(before))
(here / "results.json").write_text(json.dumps(rows, indent=1) + "\n")
