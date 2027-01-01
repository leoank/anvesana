#!/usr/bin/env python3
"""EXP-20261230-rfxeyn: does using the Logitech mouse right up to a sleep keep curiosity out of its deepest state?

On curiosity, as the desktop user, on battery, from the repo root:  notes/runs/RUN-20270101-qv8cv1/run.py
About 6 minutes: four sleeps by the lid with the receiver left in, the mouse in use, off, in use, off. The
figures come from n1x-sleep-log. About 2 a second is a bad sleep, 1 in all a good one."""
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
if not plugged():
    sys.exit("plug the receiver in first")
for i, used in enumerate((True, False, True, False), 1):
    print(f"\n{i}/4: " + ("switch the mouse on and keep moving it for the next 30 s, and until you close the lid" if used else
                         "switch the mouse off, then wait 30 s"), flush=True)
    time.sleep(30)
    n = len(sleeps())
    print("  now close the lid, wait about 40 s, open it, unlock", flush=True)
    while len(sleeps()) == n:
        time.sleep(1)
    secs, entries, watts = sleeps()[-1]
    rows.append({"mouse": used, "asleep_s": secs, "entries": entries, "per_s": entries / max(secs, 1), "w": watts})
    print(f"  asleep {secs} s, deepest state entered {entries} times", flush=True)
    (here / "results.json").write_text(json.dumps(rows, indent=1) + "\n")
print()
for r in rows:
    print(f"mouse {'in use' if r['mouse'] else 'off   '}  {r['asleep_s']:4} s  {r['entries']:4} entries  {r['per_s']:.2f} a second")
