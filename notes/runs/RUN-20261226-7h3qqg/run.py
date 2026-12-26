#!/usr/bin/env python3
"""RUN-20261226-7h3qqg for EXP-20261203-qedsce: what curiosity draws over one real night of suspend.

Run it on battery and walk away: it waits until the battery is at 95 % (its counter stalls near
full), suspends the laptop itself, and records every sleep. In the morning wake the laptop, leave it
unplugged for a minute, and press Enter here. No sudo.
    notes/runs/RUN-20261226-7h3qqg/run.py
"""
import json, os, pathlib, select, subprocess, sys, time

BAT = pathlib.Path(os.environ.get("BAT", "/sys/class/power_supply/BAT0"))
SUSPEND = os.environ.get("SUSPEND", "systemctl suspend").split()
STEP = float(os.environ.get("STEP", 10))  # seconds between samples
ASLEEP = 3 * STEP  # a longer gap between two samples was a sleep
SETTLE = 6 * STEP  # after a wake, before the counter is read
out = pathlib.Path(os.environ.get("YAJNA_RUN_DIR", pathlib.Path(__file__).parent / "out"))
out.mkdir(parents=True, exist_ok=True)


def sample():
    v = lambda n: (BAT / n).read_text().strip()
    # CLOCK_BOOTTIME goes on in suspend, and no clock correction moves it
    return {"t": time.clock_gettime(time.CLOCK_BOOTTIME), "wall": time.time(), "status": v("status"),
            "pct": int(v("capacity")), "charge": int(v("charge_now")), "volt": int(v("voltage_now"))}


def energy(a, b):  # Wh, as the experiment's earlier runs: charge used times the mean voltage
    return (a["charge"] - b["charge"]) / 1e6 * (a["volt"] + b["volt"]) / 2e6


def clock(s):
    return time.strftime("%d %b %H:%M", time.localtime(s["wall"]))


log = open(out / "samples.jsonl", "w")
sleeps, last, suspended, told = [], None, False, None
wake = None  # the first sample after a sleep, until the counter has settled
print("Press Enter to finish, in the morning, a minute after waking it.")
while True:
    s = sample()
    log.write(json.dumps(s) + "\n"); log.flush()
    if last and s["t"] - last["t"] > ASLEEP:
        if wake:  # asleep again before the last one settled
            sleeps[-1]["after"] = last
        sleeps.append({"before": last, "woke": s, "after": s})
        wake = s
        print(f"{clock(s)}  awake after {(s['t'] - last['t']) / 3600:.2f} h, battery {last['pct']} -> {s['pct']} %")
    elif wake and s["t"] - wake["t"] <= SETTLE:
        sleeps[-1]["after"] = s
    else:
        wake = None
    last = s
    if not suspended and not sleeps:
        start = int((BAT / "charge_full").read_text()) * 0.95
        state = "plugged" if s["status"] != "Discharging" else "high" if s["charge"] > start else "ready"
        if state != told:
            print({"plugged": "Unplug the charger.", "high": "Waiting for 95 %; it then suspends by itself. You can leave it.",
                   "ready": "Suspending in 10 s."}[state], flush=True)
            told = state
        if state == "ready":
            time.sleep(min(10, STEP))
            last = sample()
            suspended = True
            if subprocess.run(SUSPEND).returncode:
                print("The suspend was refused; suspend it by hand, this goes on recording.", flush=True)
            continue
    if select.select([sys.stdin], [], [], STEP)[0]:
        if not sys.stdin.readline() or sleeps:
            break
        print("No sleep recorded yet; still going. Ctrl-C stops it.")

rows, good = [], []
for x in sleeps:
    a, w, b = x["before"], x["woke"], x["after"]
    hours = (w["t"] - a["t"]) / 3600
    wh = energy(a, b)
    rows.append({"from": clock(a), "to": clock(w), "hours": round(hours, 2), "wh": round(wh, 2), "watts": round(wh / hours, 2),
                 "pct": [a["pct"], b["pct"]], "charging": b["status"] != "Discharging" or b["charge"] > a["charge"]})
    print(rows[-1])
    if not rows[-1]["charging"]:
        good.append((hours, wh))
if good:
    hours = sum(h for h, _ in good)
    full = int((BAT / "charge_full").read_text()) * int((BAT / "voltage_min_design").read_text()) / 1e12
    watts = sum(wh for _, wh in good) / hours
    res = {"sleeps": len(rows), "hours": round(hours, 2), "watts": round(watts, 2), "full_battery_hours": round(full / watts, 1) if watts > 0 else None}
else:
    res = {"sleeps": len(rows), "error": "no sleep on battery to measure"}
(out / "result.json").write_text(json.dumps({**res, "each": rows}, indent=1) + "\n")
print("===RESULT=== " + json.dumps(res))
since = f"@{int(sleeps[0]['before']['wall']) - 60}" if sleeps else "-1h"
j = subprocess.run(["journalctl", "--since", since, "--no-pager", "-o", "short-iso", "-g",
                    "PM: |systemd-sleep|s2idle|Wakeup|wakeup|Lid |critical"], capture_output=True, text=True)
j2 = subprocess.run(["journalctl", "-b", "-u", "n1x-s2idle-no-system-state", "--no-pager", "-o", "short-iso"], capture_output=True, text=True)
(out / "journal.txt").write_text(j.stdout + "--- the stopgap this boot\n" + j2.stdout)
