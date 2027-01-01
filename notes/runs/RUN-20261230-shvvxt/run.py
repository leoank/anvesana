#!/usr/bin/env python3
"""EXP-20261230-shvtg8: what the keyboard's light, a white screen and the Keyball cost on battery, one at a time.

On curiosity, in the GNOME session, on battery, Brave closed, the terminal made full-screen first (F11), from the repo root:
  notes/runs/RUN-20261230-shvvxt/run.py
About 4 minutes: seven readings of 20 s. It says what to change before each; then leave the laptop alone until the next.
CHECK=1: the same without waiting for Enter, 2 s each, for trying the script."""
import json, os, pathlib, statistics, sys, time

here = pathlib.Path(os.environ.get("YAJNA_RUN_DIR") or pathlib.Path(__file__).parent)
check = bool(os.environ.get("CHECK"))
settle, secs = (0, 2) if check else (8, 20)
bat = pathlib.Path("/sys/class/power_supply/BAT0")
STEPS = [  # name, background, what to do
    ("light on", "black", "Turn the keyboard light on, as bright as it goes (Fn+F8)."),
    ("light off", "black", "Turn the keyboard light off (Fn+F8)."),
    ("light on again", "black", "Turn the keyboard light on again, as bright as before."),
    ("light off again", "black", "Turn the keyboard light off, and leave it off."),
    ("white screen", "white", "Nothing to change: the screen goes white."),
    ("black screen", "black", "Nothing to change: the screen goes black."),
    ("Keyball out", "black", "Unplug the Keyball. Use the laptop's own keyboard for Enter."),
]


def watts():
    return int((bat / "current_now").read_text()) * int((bat / "voltage_now").read_text()) / 1e12


def cpu():
    f = [int(x) for x in pathlib.Path("/proc/stat").read_text().split("\n")[0].split()[1:]]
    return sum(f), f[3] + f[4]


if (bat / "status").read_text().strip() != "Discharging":
    sys.exit("take the charger out first")
rows = []
try:
    for i, (name, bg, todo) in enumerate(STEPS, 1):
        print(f"\033]111\a\033]110\a\n{i}/{len(STEPS)}: {todo}", flush=True)
        if not check:
            input("Then press Enter and leave the laptop alone. ")
        print("\033]11;#%s\a\033[2J\033[H" % ("ffffff" if bg == "white" else "000000"), end="", flush=True)
        time.sleep(settle)
        t0, w = cpu(), []
        for _ in range(secs):
            w.append(watts())
            time.sleep(1)
        t1 = cpu()
        busy = 1 - (t1[1] - t0[1]) / (t1[0] - t0[0])
        rows.append({"step": name, "w_median": statistics.median(w), "cpu": busy, "samples": w})
finally:
    print("\033]111\a\033]110\a\033[2J\033[H", end="", flush=True)      # the terminal's own colours again
for r in rows:
    print(f"{r['step']:16} {r['w_median']:6.2f} W   cpu {r['cpu'] * 100:4.1f} %")
if not check:
    (here / "results.json").write_text(json.dumps(rows, indent=1) + "\n")
