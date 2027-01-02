#!/usr/bin/env python3
"""EXP-20261228-shz468: does curiosity survive a night asleep when a timer wakes it for some seconds every 3 hours?
The three sleeps that never ended were opened after 9.5 to 12 h; every sleep up to 7.4 h woke.

On curiosity, in the GNOME session, from the repo root, work saved, charger and Logitech receiver out, no external display:
  notes/runs/RUN-20270102-0tw2bx/run.py try      rehearsal: does the timer wake it with the lid shut? 25 min
  notes/runs/RUN-20270102-0tw2bx/run.py night    3 h sleeps until you open the lid, 10 h or more
The timer is late, by 25 s to 11 min so far, so the rehearsal's 60 s can take 12 min.
It asks for sudo itself. Close the lid when told; with the lid shut, logind sends it back to sleep about 10 s after
each wake. Opening the lid ends it. Each step is on disk before the next, so after a hang the last line of
results.jsonl says which stretch it was."""
import json, os, pathlib, subprocess, sys, time

EVERY = {"try": 60, "night": 3 * 3600}
SYS = pathlib.Path("/sys")
STATS = SYS / "power/suspend_stats"
BAT, AC = SYS / "class/power_supply/BAT0", SYS / "class/power_supply/PSR0/online"
ALARM = SYS / "devices/platform/ACPI000E:00/dc_alarm"                # seconds from now, on battery
LID = pathlib.Path("/proc/acpi/button/lid/LID0/state")

if len(sys.argv) != 2 or sys.argv[1] not in EVERY:
    sys.exit(__doc__)
if os.geteuid() != 0:
    os.execvp("sudo", ["sudo", sys.executable, os.path.abspath(__file__), sys.argv[1]])
kind, every = sys.argv[1], EVERY[sys.argv[1]]
out = pathlib.Path(__file__).resolve().parent / "results.jsonl"


def num(p):
    return int(p.read_text())


def slept():
    """Seconds this boot has spent asleep: the boot clock counts them, the monotonic one does not."""
    return time.clock_gettime(time.CLOCK_BOOTTIME) - time.clock_gettime(time.CLOCK_MONOTONIC)


def tries():
    return num(STATS / "success") + num(STATS / "fail")


def is_open():
    return "open" in LID.read_text()


def write(**row):
    with open(out, "a") as f:
        f.write(json.dumps({"at": time.strftime("%Y-%m-%d %H:%M:%S"), "kind": kind, **row}) + "\n")
        f.flush()
        os.fsync(f.fileno())


if num(AC):
    sys.exit("take the charger out first: the failed sleeps were on battery")
if num(BAT / "capacity") < 30:
    sys.exit("battery under 30 %: charge it first")
if any(p.read_text().strip() == "046d" for p in SYS.glob("bus/usb/devices/*/idVendor")):
    sys.exit("take the Logitech receiver out first: it can make the sleep draw 20 W")
ALARM.write_text("0")
write(step="start", every_s=every, battery=num(BAT / "capacity"),
      boot=pathlib.Path("/proc/sys/kernel/random/boot_id").read_text().strip())
os.chown(out, out.parent.stat().st_uid, out.parent.stat().st_gid)
print("Close the lid now. " + ("Open it after 25 minutes, not before." if kind == "try" else "Open it after 10 hours or more."), flush=True)

n, total = 0, 0.0
try:
    while True:
        s, t, since = slept(), tries(), time.monotonic()
        ALARM.write_text(str(every))
        write(step="alarm set", n=n + 1)
        while tries() == t:
            if n and is_open():
                break                                                # opened in the seconds awake
            if not is_open() and time.monotonic() - since > 60:      # logind did not do it
                write(step="suspended by this script", n=n + 1)
                subprocess.run(["systemctl", "suspend"], check=True)
                since = time.monotonic()
            time.sleep(0.5)
        if tries() == t:
            break
        n, asleep = n + 1, slept() - s
        total += asleep
        time.sleep(2)                                                # the lid's state follows the wake
        by = "the lid" if is_open() else "the timer" if asleep >= every - 5 else "something else"
        write(step="awake", n=n, asleep_s=round(asleep), by=by, battery=num(BAT / "capacity"))
        print(f"  sleep {n}: {asleep:.0f} s, ended by {by}, battery {num(BAT / 'capacity')} %", flush=True)
        if is_open():
            break
except KeyboardInterrupt:
    pass
finally:
    ALARM.write_text("0")
write(step="end", sleeps=n, asleep_s=round(total))
print(f"{n} sleeps, {total / 3600:.1f} h asleep, all woke. Results in {out}")
