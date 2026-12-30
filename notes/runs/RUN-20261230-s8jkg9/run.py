#!/usr/bin/env python3
"""EXP-20261230-s6j9t6: what does curiosity's panel at 60 Hz save on battery against 120 Hz, both with variable refresh?

On curiosity, in the GNOME session, on battery, lid open, no external monitor, from the repo root:
  notes/runs/RUN-20261230-s8jkg9/run.py
About 8 minutes: 8 turns of 45 s in the order 60 120 120 60 120 60 60 120, so that a slow drift cancels. Leave the
laptop alone meanwhile, with nothing moving on the screen, no video and no build. The screen goes dark at each change.
n1x-display-power is stopped meanwhile and started again at the end. CHECK=1: two turns of 5 s, no change of mode."""
import json, os, pathlib, re, statistics, subprocess, sys, time

here = pathlib.Path(os.environ.get("YAJNA_RUN_DIR") or pathlib.Path(__file__).parent)
check = bool(os.environ.get("CHECK"))
order, settle, secs = ([60, 120], 1, 5) if check else ([60, 120, 120, 60, 120, 60, 60, 120], 12, 45)
bat = pathlib.Path("/sys/class/power_supply/BAT0")
sc = ["systemctl", "--user"]
env = subprocess.run([*sc, "show", "n1x-display-power", "-p", "Environment"], capture_output=True, text=True, check=True).stdout
gdctl = re.search(r"/nix/store/[a-z0-9]+-mutter-[0-9.]+", env)[0] + "/bin/gdctl"


def num(f):
    return int((bat / f).read_text())


def mode(hz):
    if not check:
        subprocess.run([gdctl, "set", "--logical-monitor", "--primary", "--scale", "2.0", "--monitor", "eDP-1",
                        "--mode", f"3840x2400@{hz}.000+vrr", "--color-mode", "bt2100"], check=True)


if (bat / "status").read_text().strip() != "Discharging":
    sys.exit("take the charger out first")
shown = subprocess.run([gdctl, "show"], capture_output=True, text=True, check=True).stdout
if len(re.findall(r"Monitor .* \(", shown)) != 1 or "Monitor eDP-1" not in shown:
    sys.exit("only the built-in panel must be on: unplug the external monitor")
rows = []
if not check:
    subprocess.run([*sc, "stop", "n1x-display-power"], check=True)
awake = subprocess.Popen(["systemd-inhibit", "--what=idle:sleep", "--why=measuring the panel", "sleep", "900"])
gnome = subprocess.Popen(["gnome-session-inhibit", "--inhibit", "idle", "sleep", "900"])
try:
    for i, hz in enumerate(order, 1):
        mode(hz)
        time.sleep(settle)
        w = []
        for _ in range(secs):
            w.append(num("current_now") * num("voltage_now") / 1e12)
            time.sleep(1)
        load = float(pathlib.Path("/proc/loadavg").read_text().split()[0])
        rows.append({"turn": i, "hz": hz, "w": statistics.mean(w), "w_median": statistics.median(w), "load": load, "samples": w})
        print(f"{i}/{len(order)}  {hz:3} Hz  {rows[-1]['w']:.2f} W (median {rows[-1]['w_median']:.2f})  load {load}", flush=True)
finally:
    awake.terminate()
    gnome.terminate()
    if not check:
        subprocess.run([*sc, "start", "n1x-display-power"], check=True)
        print("n1x-display-power started again")
a, b = ([r["w_median"] for r in rows if r["hz"] == hz] for hz in (60, 120))
print(f"60 Hz {statistics.mean(a):.2f} W, 120 Hz {statistics.mean(b):.2f} W: 120 Hz costs {statistics.mean(b) - statistics.mean(a):+.2f} W"
      f" (turns of the same rate differ by up to {max(max(a) - min(a), max(b) - min(b)):.2f} W)")
if not check:
    (here / "results.json").write_text(json.dumps(rows, indent=1) + "\n")
