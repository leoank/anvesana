#!/usr/bin/env bash
# RUN-20261204-3fm6df for EXP-20261203-qedsce: at which stage of suspend does curiosity's draw
# go up? The rerun of RUN-20261203-t2x1yw, which measured nothing: its battery counter was
# stalled near full, its 180-s holds tripped systemd's 3-min service watchdogs (journald,
# logind, timesyncd killed), and the greeter session logind's restart brought up hung n1x-pen
# on the SPARKDATA automount, so the last two arms failed to freeze.
#
# The kernel's suspend test (/sys/power/pm_test) stops a suspend after a chosen stage, holds
# there for pm_test_delay seconds (busy-waiting on one CPU), then resumes by itself. Each
# round has six arms of HOLD (90) seconds, the screen blanked before each, the battery's
# charge counter read just before and just after; ROUNDS (2) rounds:
#   awake     no suspend: the script sleeps (reference)
#   busy      no suspend, one CPU spinning in a shell loop (the control for the holds' spin)
#   freezer   user space frozen, after the PM notifiers (NVIDIA's pre-suspend among them)
#   devices   + every driver's suspend callback (GPU, USB, NVMe, audio, Wi-Fi, ...)
#   platform  + late and noirq suspend (n1x-lps0's LPS0 _DSM calls to the EC are here)
#   s2idle    a real suspend-to-idle, woken by the ACPI time-and-alarm DC timer (late by
#             25-376 s in earlier runs: its own length is measured, not assumed)
# The suspends are written to /sys/power/state directly, not through logind, so GNOME is not
# told and does not lock the screen. Service watchdogs are off for the run (`systemctl
# service-watchdogs no`, restored at the end): user space is frozen during a hold while
# CLOCK_MONOTONIC runs on, and sd-event services ping only every 1/2-3/4 of WatchdogSec.
#
# On curiosity, in the GNOME session, from the repo root, in an ordinary terminal:
#   notes/runs/RUN-20261204-3fm6df/run.sh
# It asks for sudo once and runs as root from then on. Battery at 95 % or less, charger
# unplugged, lid open, on a desk, hands off for ~30 min until it says it is done.
set -euo pipefail

if [ "$(id -u)" != 0 ]; then
  # Root from here on; keep this shell's tools (python3 may come from a dev shell) and session.
  exec sudo env PATH="$PATH" RUN_USER="$(id -un)" RUN_UID="$(id -u)" RUN_GID="$(id -g)" \
    YAJNA_RUN_DIR="${YAJNA_RUN_DIR:-}" HOLD="${HOLD:-90}" ROUNDS="${ROUNDS:-2}" "$0" "$@"
fi
: "${RUN_USER:?run it as yourself, not as root: it re-runs itself under sudo}"

out="${YAJNA_RUN_DIR:-$(dirname "$0")/out}"
mkdir -p "$out"
out=$(cd "$out" && pwd)
hold=$HOLD
rounds=$ROUNDS
bat=/sys/class/power_supply/BAT0
tad=$(readlink -f /sys/class/rtc/rtc1/device)        # ACPI000E, the time-and-alarm device
grep -q ACPI000E <<<"$tad" || { echo "rtc1 is not the ACPI time-and-alarm device" >&2; exit 1; }
[ "$(cat /sys/class/power_supply/PSR0/online)" = 0 ] || { echo "unplug the charger first" >&2; exit 1; }
# Near full the gauge stops counting and later snaps to charge_full (RUN-20261203-t2x1yw).
cap=$(cat $bat/capacity)
[ "$cap" -le 95 ] || { echo "battery at $cap %: run it at 95 % or less (the charge counter stalls near full)" >&2; exit 1; }
echo "Checking that the battery's charge counter is counting (30 s)."
c0=$(cat $bat/charge_now); sleep 30; c1=$(cat $bat/charge_now)
[ $(( c0 - c1 )) -ge 2000 ] || { echo "the charge counter fell $(( (c0 - c1) / 1000 )) mAh in 30 s (expected ~5): it is not counting yet; try again later" >&2; exit 1; }

psm() {   # mutter's power-save mode, in the user's session: 0 on, 3 off
  sudo -u "$RUN_USER" env DBUS_SESSION_BUS_ADDRESS="unix:path=/run/user/$RUN_UID/bus" \
    gdbus call --session --dest org.gnome.Mutter.DisplayConfig --object-path /org/gnome/Mutter/DisplayConfig \
    --method org.freedesktop.DBus.Properties.Set org.gnome.Mutter.DisplayConfig PowerSaveMode "<int32 $1>" >/dev/null
}
test0=$(sed -E 's/.*\[([a-z]+)\].*/\1/' /sys/power/pm_test)
delay0=$(cat /sys/module/suspend/parameters/pm_test_delay)
wd0=$(systemctl service-watchdogs)
cleanup() {
  echo "$test0" > /sys/power/pm_test || true
  echo "$delay0" > /sys/module/suspend/parameters/pm_test_delay || true
  echo 0 > /sys/power/pm_debug_messages || true
  systemctl service-watchdogs "$wd0" || true
  psm 0 || true
  chown -R "$RUN_UID:$RUN_GID" "$out" || true
}
trap cleanup EXIT

reading() {   # arm, round, when: one line of battery and temperature
  local hot=0 z t
  for z in /sys/class/thermal/thermal_zone*; do
    case ${z##*/} in thermal_zone1|thermal_zone2) continue ;; esac   # not temperatures
    t=$(cat "$z/temp"); [ "$t" -gt "$hot" ] && hot=$t
  done
  printf '%s %s %s %s %s %s %s %s\n' "$1" "$2" "$3" "$(date +%s.%N | cut -c1-14)" "$(cat $bat/charge_now)" \
    "$(cat $bat/voltage_now)" "$(cat $bat/current_now)" "$hot"
}
domains() {   # arm, round, when: the cluster, package and system domains' idle states
  local d
  for d in /sys/kernel/debug/pm_genpd/ACPI0010:*; do
    echo "== ${d##*/}"; cat "$d/idle_states"
  done > "$out/domains-$2-$1-$3.txt"
}

{ uname -r; cat /proc/cmdline; cat /sys/power/mem_sleep
  grep -E 'EnableS0ix|PreserveVideo|DynamicPower' /proc/driver/nvidia/params || true
  echo "brightness $(cat /sys/class/backlight/*/brightness)/$(cat /sys/class/backlight/*/max_brightness)"
  echo "battery $cap %, charge counter fell $(( (c0 - c1) / 1000 )) mAh in 30 s before the run"
  echo "pm_test was $test0, pm_test_delay was $delay0, service watchdogs were $wd0"
  echo "hold $hold s, $rounds rounds"; } > "$out/env.txt"
: > "$out/readings.txt"
: > "$out/arms.txt"
since=$(date '+%Y-%m-%d %H:%M:%S')
systemctl service-watchdogs no
echo 1 > /sys/power/pm_debug_messages
echo "$hold" > /sys/module/suspend/parameters/pm_test_delay

arm() {   # name, round
  local rc=0 f0 s0
  echo "== round $2/$rounds, $1 ($(date +%H:%M:%S)): ${hold} s. Hands off."
  psm 3; sleep 5
  domains "$1" "$2" before
  f0=$(cat /sys/power/suspend_stats/fail); s0=$(cat /sys/power/suspend_stats/success)
  reading "$1" "$2" before >> "$out/readings.txt"
  case $1 in
    awake) sleep "$hold" ;;
    busy) timeout "$hold" sh -c 'while :; do :; done' || true ;;
    s2idle)
      echo none > /sys/power/pm_test
      echo "$hold" > "$tad/dc_alarm"
      echo freeze > /sys/power/state || rc=$? ;;
    *)
      echo "$1" > /sys/power/pm_test
      echo freeze > /sys/power/state || rc=$? ;;
  esac
  reading "$1" "$2" after >> "$out/readings.txt"
  domains "$1" "$2" after
  echo "$1 $2 rc=$rc suspend_success+=$(( $(cat /sys/power/suspend_stats/success) - s0 )) fail+=$(( $(cat /sys/power/suspend_stats/fail) - f0 ))" >> "$out/arms.txt"
  echo none > /sys/power/pm_test
  # Let the battery's counter and the system settle before the next arm.
  sleep 20
}

for r in $(seq "$rounds"); do
  for a in awake busy freezer devices platform s2idle; do arm "$a" "$r"; done
done
psm 0
journalctl --no-pager -o short-monotonic --since "$since" > "$out/journal.txt" 2>&1 || true

python3 -I - "$out" > "$out/result.txt" <<'EOF'
import json, os, sys
d = sys.argv[1]
r = {}
for l in open(os.path.join(d, "readings.txt")):
    arm, rnd, when, t, charge, volt, cur, hot = l.split()
    r.setdefault(arm, {}).setdefault(rnd, {})[when] = dict(t=float(t), charge=int(charge), volt=int(volt), hot=int(hot))
status = {}
for l in open(os.path.join(d, "arms.txt")):
    arm, rnd, rest = l.split(" ", 2)
    status.setdefault(arm, {})[rnd] = rest.strip()
arms = {}
for arm, rounds in r.items():
    secs = wh = mah = 0.0
    per = []
    for rnd, x in sorted(rounds.items()):
        b, a = x["before"], x["after"]
        s = a["t"] - b["t"]
        e = (b["charge"] - a["charge"]) / 1e6 * (b["volt"] + a["volt"]) / 2e6
        per.append({"round": rnd, "secs": round(s), "mah": round((b["charge"] - a["charge"]) / 1000, 1),
                    "w": round(e / (s / 3600), 2), "hot_after_c": a["hot"] / 1000,
                    "status": status.get(arm, {}).get(rnd, "")})
        secs += s; wh += e; mah += (b["charge"] - a["charge"]) / 1000
    arms[arm] = {"w": round(wh / (secs / 3600), 2), "secs": round(secs), "mah": round(mah, 1), "rounds": per}
print("===RESULT=== " + json.dumps(arms))
EOF
cat "$out/result.txt"
echo "Done. You can use the machine again."
