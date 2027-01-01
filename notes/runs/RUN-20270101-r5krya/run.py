#!/usr/bin/env python3
"""EXP-20261230-rfxeyn: can curiosity sleep well with the Logitech receiver left in and its mouse used?

On curiosity, on battery, the receiver in, the mouse on, from the repo root:  notes/runs/RUN-20270101-r5krya/run.py   (asks for sudo)
About 10 minutes: six sleeps by the lid, the mouse used before each:
  as it is     nothing changed
  no wake      the receiver may not wake the laptop (power/wakeup = disabled)
  taken off    the receiver is logically unplugged before the sleep (authorized = 0), and back after it
All settings are put back at the end, also after Ctrl+C. Figures from n1x-sleep-log; about 2 entries a second is bad."""
import json, os, pathlib, re, subprocess, sys, time

if os.geteuid() != 0:
    os.execvp("sudo", ["sudo", sys.executable, os.path.abspath(__file__)])
here = pathlib.Path(__file__).resolve().parent
AFTER = re.compile(r"after: asleep (\d+) s, deepest state entered (\d+) times, (-?[\d.]+) W")
dev = next((f.parent for f in pathlib.Path("/sys/bus/usb/devices").glob("*/idVendor") if f.read_text().strip() == "046d"
            and (f.parent / "idProduct").read_text().strip() == "c548"), None)
if not dev:
    sys.exit("plug the receiver in first")
if pathlib.Path("/sys/class/power_supply/BAT0/status").read_text().strip() != "Discharging":
    sys.exit("take the charger out first")
wake, auth = dev / "power/wakeup", dev / "authorized"
before = wake.read_text().strip()


def sleeps():
    log = subprocess.run(["journalctl", "-b", "-t", "n1x-sleep-log", "-o", "cat", "--no-pager"], capture_output=True, text=True).stdout
    return [(int(a), int(b), float(c)) for a, b, c in AFTER.findall(log)]


def back():
    if auth.read_text().strip() == "0":
        auth.write_text("1")
        time.sleep(3)
    wake.write_text(before)


rows = []
try:
    for i, arm in enumerate(("as it is", "no wake", "taken off", "no wake", "taken off", "as it is"), 1):
        print(f"\n{i}/6 ({arm}): move the mouse for 20 s", flush=True)
        time.sleep(20)
        if arm == "no wake":
            wake.write_text("disabled")
        elif arm == "taken off":
            auth.write_text("0")
        n = len(sleeps())
        print("  now close the lid, wait about 40 s, open it, unlock", flush=True)
        while len(sleeps()) == n:
            time.sleep(1)
        secs, entries, watts = sleeps()[-1]
        back()
        rows.append({"arm": arm, "asleep_s": secs, "entries": entries, "per_s": entries / max(secs, 1), "w": watts})
        print(f"  asleep {secs} s, deepest state entered {entries} times", flush=True)
finally:
    back()
    out = here / "results.json"
    out.write_text(json.dumps(rows, indent=1) + "\n")
    os.chown(out, here.stat().st_uid, here.stat().st_gid)
print()
for r in rows:
    print(f"{r['arm']:10} {r['asleep_s']:4} s  {r['entries']:4} entries  {r['per_s']:.2f} a second")
