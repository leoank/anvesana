#!/usr/bin/env python3
"""EXP-20261230-shvtg8: what the keyboard light costs at lower levels of white, on battery.

On curiosity, on battery, Brave closed, the light switched on at its brightest (Fn+F8), from the repo root:
  sudo $(which python3) notes/runs/RUN-20270101-q2tnzf/run.py
About 90 s; leave the laptop alone. Look at the keys at each level: at the end it asks which is the lowest that is enough.
Nothing is saved in the keyboard's controller; the light is left at the level you name.
CHECK=1 tries the script without the controller, as the desktop user."""
import importlib.util, json, os, pathlib, statistics, sys, time

sys.dont_write_bytecode = True      # under sudo it would leave files of root in scripts/
here = pathlib.Path(__file__).resolve().parent
spec = importlib.util.spec_from_file_location("light", here.parents[2] / "scripts/msi-mystic-light.py")
light = importlib.util.module_from_spec(spec)
spec.loader.exec_module(light)
check = bool(os.environ.get("CHECK"))
settle, secs = (0, 1) if check else (4, 8)
bat = pathlib.Path("/sys/class/power_supply/BAT0")
LEVELS = [100, 50, 25, 12, 5, 0, 100]      # per cent of full white; the first again at the end, against drift


def set_level(pct):
    if not check:
        v = round(255 * pct / 100)
        c.select()
        c.style(light.STYLES["steady"], stops=light.solid((v, v, v)))


def watts():
    return int((bat / "current_now").read_text()) * int((bat / "voltage_now").read_text()) / 1e12


if not check and (bat / "status").read_text().strip() != "Discharging":
    sys.exit("take the charger out first")
c = None if check else light.Controller()
rows = []
for pct in LEVELS:
    set_level(pct)
    time.sleep(settle)
    w = []
    for _ in range(secs):
        w.append(watts())
        time.sleep(1)
    rows.append({"percent": pct, "w_median": statistics.median(w), "samples": w})
    print(f"{pct:3} %  {rows[-1]['w_median']:6.2f} W", flush=True)
off = next(r["w_median"] for r in rows if r["percent"] == 0)
print("the light costs: " + ", ".join(f"{r['percent']} % {r['w_median'] - off:+.2f} W" for r in rows))
if check:
    sys.exit()
enough = ""
while enough not in {str(p) for p in LEVELS}:
    enough = input("Which is the lowest level that is enough to type by? [100/50/25/12/5/0] ").strip()
set_level(int(enough))
out = here / "results.json"
out.write_text(json.dumps({"levels": rows, "enough": int(enough)}, indent=1) + "\n")
owner = here.stat()
os.chown(out, owner.st_uid, owner.st_gid)
