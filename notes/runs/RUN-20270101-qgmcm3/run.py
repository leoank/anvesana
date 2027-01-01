#!/usr/bin/env python3
"""EXP-20261230-rfxeyn: does the Logitech receiver keep curiosity out of its deepest state while it sleeps?

On curiosity, as the desktop user, on battery, from the repo root:  notes/runs/RUN-20270101-qgmcm3/run.py
About 6 minutes: four sleeps by the lid, the receiver out, in, out, in. The figures come from n1x-sleep-log. Each sleep
starts at least 30 s after the last wake: two sleeps within 10 s of one were good with the receiver in."""
import json, os, pathlib, re, subprocess, sys, time

here = pathlib.Path(os.environ.get("YAJNA_RUN_DIR") or pathlib.Path(__file__).parent)
AFTER = re.compile(r"after: asleep (\d+) s, deepest state entered (\d+) times, (-?[\d.]+) W")


def plugged():
    return any(f.read_text().strip() == "046d" and (f.parent / "idProduct").read_text().strip() == "c548"
               for f in pathlib.Path("/sys/bus/usb/devices").glob("*/idVendor"))


def sleeps():
    log = subprocess.run(["journalctl", "-b", "-t", "n1x-sleep-log", "-o", "cat", "--no-pager"], capture_output=True, text=True).stdout
    return [(int(a), int(b), float(c)) for a, b, c in AFTER.findall(log)]


if pathlib.Path("/sys/class/power_supply/BAT0/status").read_text().strip() != "Discharging":
    sys.exit("take the charger out first")
rows = []
for i, want in enumerate((False, True, False, True), 1):
    print(f"\n{i}/4: {'plug the receiver in' if want else 'take the receiver out'}", flush=True)
    while plugged() != want:
        time.sleep(1)
    print("  now wait 30 s", flush=True)
    time.sleep(30)
    n = len(sleeps())
    print("  close the lid, wait about 40 s, open it, unlock", flush=True)
    while len(sleeps()) == n:
        time.sleep(1)
    secs, entries, watts = sleeps()[-1]
    rows.append({"receiver": want, "asleep_s": secs, "entries": entries, "per_s": entries / max(secs, 1), "w": watts})
    print(f"  asleep {secs} s, deepest state entered {entries} times", flush=True)
    (here / "results.json").write_text(json.dumps(rows, indent=1) + "\n")
print()
for r in rows:
    print(f"receiver {'in ' if r['receiver'] else 'out'}  {r['asleep_s']:4} s  {r['entries']:4} entries  {r['per_s']:.2f} a second")
