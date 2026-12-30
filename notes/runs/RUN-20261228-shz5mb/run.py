#!/usr/bin/env python3
"""EXP-20261228-shz468: does curiosity wake from every sleep? Each step is on disk before the next one starts, so after
a hang the last line of results.jsonl says which sleep it was and how it began.

On curiosity, in the GNOME session, from the repo root, work saved, charger out, no external display:
  notes/runs/RUN-20261228-shz5mb/run.py lid      10 short sleeps: you close and open the lid; about 10 min
  notes/runs/RUN-20261228-shz5mb/run.py night    one sleep by the lid, for as long as you like (8 h or more)
  notes/runs/RUN-20261228-shz5mb/run.py button   5 short sleeps: you press the power button while it wakes; about 5 min
  notes/runs/RUN-20261228-shz5mb/run.py timer    30 sleeps of 60 s, lid open, woken by a timer; about 45 min
It asks for sudo itself. Ctrl+C stops it. Each kind writes results.jsonl in its own run's directory."""
import json, os, pathlib, subprocess, sys, time

KINDS = {"lid": ("RUN-20261228-shz5mb", 10), "night": ("RUN-20261228-shz5ww", 1), "timer": ("RUN-20261228-shz64x", 30),
         "button": ("RUN-20261230-rfxfdx", 5)}
SECS = 60       # asleep, in the timer kind
GAP = 15        # awake between sleeps
SYS = pathlib.Path("/sys")
STATS = SYS / "power/suspend_stats"
BAT, AC = SYS / "class/power_supply/BAT0", SYS / "class/power_supply/PSR0/online"
TAD = SYS / "devices/platform/ACPI000E:00"
DEEP = SYS / "kernel/debug/pm_genpd/ACPI0010:65536/idle_states"      # the whole chip's deepest state

if len(sys.argv) != 2 or sys.argv[1] not in KINDS:
    sys.exit(__doc__)
if os.geteuid() != 0:
    os.execvp("sudo", ["sudo", sys.executable, os.path.abspath(__file__), sys.argv[1]])

kind = sys.argv[1]
run, count = KINDS[kind]
out = pathlib.Path(__file__).resolve().parents[1] / run / "results.jsonl"
out.parent.mkdir(exist_ok=True)


def num(p):
    return int(p.read_text())


def slept():
    """Seconds this boot has spent asleep: the boot clock counts them, the monotonic one does not."""
    return time.clock_gettime(time.CLOCK_BOOTTIME) - time.clock_gettime(time.CLOCK_MONOTONIC)


def deep():
    """How often the chip entered its deepest state during sleeps."""
    return sum(int(l.split()[6]) for l in DEEP.read_text().splitlines() if l[:1] == "S" and l[1:2].isdigit())


def state():
    return {"slept": slept(), "deep": deep(), "ok": num(STATS / "success"), "fail": num(STATS / "fail"),
            "mAh": num(BAT / "charge_now") / 1000, "battery": num(BAT / "capacity")}


def write(**row):
    row = {"at": time.strftime("%Y-%m-%d %H:%M:%S"), "kind": kind, **row}
    with open(out, "a") as f:
        f.write(json.dumps(row) + "\n")
        f.flush()
        os.fsync(f.fileno())


def kernel_errors(since):
    r = subprocess.run(["journalctl", "-k", "-p", "err", "-o", "cat", "--no-pager", f"--since=@{since:.0f}"],
                       capture_output=True, text=True, timeout=30)
    return [l for l in r.stdout.splitlines() if l and not l.startswith("-- ")]


if num(AC):
    sys.exit("take the charger out first: the failed sleep was on battery")
if num(BAT / "capacity") < 30:
    sys.exit("battery under 30 %: charge it first")
s = state()                                                          # every file must be readable before the first sleep
write(step="start", boot=pathlib.Path("/proc/sys/kernel/random/boot_id").read_text().strip(), count=count, **s)
owner = pathlib.Path(__file__).stat()
for p in (out.parent, out):
    os.chown(p, owner.st_uid, owner.st_gid)

done = 0
try:
    for i in range(1, count + 1):
        a, t0 = state(), time.time()
        write(step="before", n=i, **a)
        if kind == "timer":
            print(f"{i}/{count}: asleep for {SECS} s, then a timer wakes it", flush=True)
            (TAD / "dc_alarm").write_text(str(SECS + 5))             # 5 s for GNOME to lock and the sleep to begin
            subprocess.run(["systemctl", "suspend"], check=True)
        elif kind == "lid":
            print(f"{i}/{count}: close the lid, wait 20 s, open it. When the lock screen shows, unlock and look here.", flush=True)
        elif kind == "button":
            print(f"{i}/{count}: close the lid, wait 20 s, open it and press the power button at once, as when it hung. "
                  "When the lock screen shows, unlock and look here.", flush=True)
        else:
            print("Close the lid now. Open it in the morning, then unlock and look here.", flush=True)
        while (b := state())["ok"] + b["fail"] == a["ok"] + a["fail"]:
            time.sleep(1)
        time.sleep(5)                                                # let late errors reach the log
        b, errors = state(), kernel_errors(t0)
        asleep = b["slept"] - a["slept"]
        write(step="awake", n=i, asleep_s=round(asleep, 1), deep_entries=b["deep"] - a["deep"],
              failed=b["fail"] - a["fail"], used_mAh=round(a["mAh"] - b["mAh"], 1), battery=b["battery"], kernel_errors=errors)
        note = " LATE: the timer did not wake it" if kind == "timer" and asleep > SECS + 30 else ""
        print(f"  awake after {asleep:.0f} s, deepest state entered {b['deep'] - a['deep']} times, "
              f"{len(errors)} kernel errors{note}", flush=True)
        done = i
        if i < count:
            time.sleep(GAP - 5 if kind == "timer" else 1)
except KeyboardInterrupt:
    pass
finally:
    if kind == "timer":
        (TAD / "dc_alarm").write_text("0")
write(step="end", done=done)
print(f"{done} of {count} sleeps woke. Results in {out}")
