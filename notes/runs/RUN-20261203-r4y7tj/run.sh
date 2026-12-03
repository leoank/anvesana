#!/usr/bin/env bash
# RUN-20261203-r4y7tj for EXP-20261203-qedsce, the S0ix arm: RUN-20261203-qethzp's script on a
# boot with nvidia.NVreg_EnableS0ixPowerManagement=1, the before-reading moved after the sudo
# prompt and the result kept in out/result.txt. How much power does curiosity draw in
# s2idle? One timed suspend on battery, woken by the ACPI time-and-alarm device's DC timer,
# with the battery's charge counter read either side.
#
# On curiosity, in the GNOME session, from the repo root:
#   notes/runs/RUN-20261203-r4y7tj/run.sh            # 15 min asleep
#   SECS=600 notes/runs/RUN-20261203-r4y7tj/run.sh   # another length
# Charger unplugged, lid open, machine on a desk (not in a bag). Leave it alone until it wakes;
# if the timer does not wake it, press the power button after SECS and say so.
# The same script serves the other arms of the experiment (another boot's kernel command line
# or driver option): it records what it ran under.
set -euo pipefail

out="${YAJNA_RUN_DIR:-$(dirname "$0")/out}"
mkdir -p "$out"
secs=${SECS:-900}
bat=/sys/class/power_supply/BAT0
tad=$(readlink -f /sys/class/rtc/rtc1/device)        # ACPI000E, the time-and-alarm device
gpu=/sys/bus/pci/devices/000f:01:00.0
grep -q ACPI000E <<<"$tad" || { echo "rtc1 is not the ACPI time-and-alarm device" >&2; exit 1; }
[ "$(cat /sys/class/power_supply/PSR0/online)" = 0 ] || { echo "unplug the charger first" >&2; exit 1; }

snap() {   # label: one JSON object with the battery, temperatures, fan, GPU and sleep counters
  python3 -I - "$1" "$bat" "$gpu" <<'EOF'
import glob, json, os, sys, time
label, bat, gpu = sys.argv[1:4]
def rd(p):
    try: return open(p).read().strip()
    except OSError: return None
cpu0 = "/sys/devices/system/cpu/cpu0/cpuidle"
print(json.dumps({
    "label": label, "t": round(time.time(), 1),
    "charge_uah": int(rd(bat + "/charge_now")), "voltage_uv": int(rd(bat + "/voltage_now")),
    "current_ua": int(rd(bat + "/current_now")), "capacity": int(rd(bat + "/capacity")),
    "temps_mc": {os.path.basename(z): int(rd(z + "/temp")) for z in sorted(glob.glob("/sys/class/thermal/thermal_zone*"))},
    "fan": {k: rd("/sys/class/hwmon/hwmon1/" + k) for k in ("fan1_input", "fan1_target", "power1_input")},
    "gpu": {"runtime_status": rd(gpu + "/power/runtime_status"), "power_state": rd(gpu + "/power_state")},
    "suspend_success": int(rd("/sys/power/suspend_stats/success")),
    "suspend_fail": int(rd("/sys/power/suspend_stats/fail")),
    "wakeup_irq": rd("/sys/power/pm_wakeup_irq"),
    "cpuidle": {os.path.basename(s): {"name": rd(s + "/name"), "usage": int(rd(s + "/usage")),
                                     "s2idle_usage": rd(s + "/s2idle/usage")}
                for s in sorted(glob.glob(cpu0 + "/state*"))},
}))
EOF
}

# What this arm ran under.
{ uname -r; cat /proc/cmdline; cat /sys/power/mem_sleep
  grep -E 'EnableS0ix|PreserveVideo|DynamicPower|UseKernelSuspend' /proc/driver/nvidia/params || true
  cat /proc/driver/nvidia/version 2>/dev/null || true; } > "$out/env.txt"
grep -H . /sys/bus/*/devices/*/power/wakeup 2>/dev/null | grep enabled > "$out/wakeup-enabled.txt" || true
cp /proc/interrupts "$out/interrupts-before.txt"

# Awake reference: a minute of the battery's own current reading, screen on, idle.
echo "Awake reference: 60 s, leave the machine idle."
: > "$out/awake.jsonl"
for _ in $(seq 12); do snap awake >> "$out/awake.jsonl"; sleep 5; done
sudo -v
snap before > "$out/before.json"
echo "Suspending for $secs s (DC alarm on ${tad##*/}). Do not touch it until it wakes."
sudo sh -c "echo $secs > $tad/dc_alarm"
t_arm=$(date +%s)
since=$(date '+%Y-%m-%d %H:%M:%S')
s0=$(cat /sys/power/suspend_stats/success)
systemctl suspend
# User space freezes inside the sleep below and continues after the resume.
# Wait for the next successful suspend; a failed attempt (a task refusing to freeze) is
# retried by the kernel, so failures are counted, not waited on. Give up after SECS + 10 min.
f0=$(cat /sys/power/suspend_stats/fail)
while [ "$(cat /sys/power/suspend_stats/success)" = "$s0" ] && [ $(( $(date +%s) - t_arm )) -lt $((secs + 600)) ]; do
  sleep 1
done
echo "suspend failures during the run: $(( $(cat /sys/power/suspend_stats/fail) - f0 ))" > "$out/suspend-failures.txt"
snap after > "$out/after.json"
t_wake=$(date +%s)
cp /proc/interrupts "$out/interrupts-after.txt"
{ echo "dc_alarm=$(cat "$tad/dc_alarm")"; echo "dc_status=$(cat "$tad/dc_status")"; } > "$out/tad-after.txt"
# The charge counter may lag the resume: read it on for two minutes.
: > "$out/settle.jsonl"
for _ in $(seq 24); do sleep 5; snap settle >> "$out/settle.jsonl"; done
journalctl --no-pager -o short-iso --since "$since" > "$out/journal.txt" 2>&1 || true

python3 -I - "$out" "$t_arm" "$t_wake" "$secs" > "$out/result.txt" <<'EOF'
import json, os, sys, statistics
d, t_arm, t_wake, secs = sys.argv[1], int(sys.argv[2]), int(sys.argv[3]), int(sys.argv[4])
load = lambda n: json.load(open(os.path.join(d, n)))
lines = lambda n: [json.loads(l) for l in open(os.path.join(d, n))]
awake, b, a, settle = lines("awake.jsonl"), load("before.json"), load("after.json"), lines("settle.jsonl")
w = lambda s: s["current_ua"] * s["voltage_uv"] / 1e12
asleep_s = t_wake - t_arm
# Charge used from just before the suspend to the last settled reading, minus the awake draw
# after the resume (taken at the awake reference's rate), over the time asleep.
last = settle[-1]
v = statistics.mean([b["voltage_uv"], last["voltage_uv"]]) / 1e6
awake_w = statistics.mean(w(s) for s in awake)
used_wh = (b["charge_uah"] - last["charge_uah"]) / 1e6 * v
awake_after_wh = awake_w * (last["t"] - a["t"]) / 3600
sleep_w = (used_wh - awake_after_wh) / (asleep_s / 3600)
hot = lambda s: max(t for t in s["temps_mc"].values() if 0 < t < 110000) / 1000
print("===RESULT=== " + json.dumps({
    "asleep_s": asleep_s, "alarm_s": secs, "woke_on_alarm": abs(asleep_s - secs) <= 30,
    "sleep_w": round(sleep_w, 2), "awake_w": round(awake_w, 2),
    "charge_used_mah": round((b["charge_uah"] - last["charge_uah"]) / 1000, 1),
    "charge_at_resume_mah": round((b["charge_uah"] - a["charge_uah"]) / 1000, 1),
    "temp_before_c": hot(b), "temp_after_c": hot(a),
    "fan_before": b["fan"], "fan_after": a["fan"],
    "gpu_before": b["gpu"], "wakeup_irq": a["wakeup_irq"],
    "nvidia_s0ix": "EnableS0ixPowerManagement: 1" in open(os.path.join(d, "env.txt")).read(),
    "s2idle_entries": {k: (int(a["cpuidle"][k]["s2idle_usage"] or 0) - int(b["cpuidle"][k]["s2idle_usage"] or 0))
                       for k in a["cpuidle"]},
}))
EOF
cat "$out/result.txt"
