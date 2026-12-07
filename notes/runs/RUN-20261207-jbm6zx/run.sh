#!/usr/bin/env bash
# RUN-20261207-jbm6zx for EXP-20261203-qedsce: does curiosity's extra s2idle power come with
# the firmware's deep idle states? RUN-20261204-3fm6df found every suspend stage the kernel
# can hold at or below awake idle (6-10 W), and only the real s2idle loop at 15.5 W, with the
# system power domain (ACPI0010:65536) entered about twice a second for nearly all of it.
#
# The CPUs have two idle states: LPI-0 (WFI) and LPI-1 (core off). The cluster, package and
# system domains can only power down below CPUs in LPI-1, so disabling LPI-1 on every CPU
# (cpuidle's per-state `disable`, at runtime) keeps the whole hierarchy out of its deep
# states; s2idle then idles the CPUs in WFI. Arms per round:
#   s2idle      a real suspend-to-idle as usual, woken by the ACPI time-and-alarm DC timer
#   s2idle-wfi  the same with LPI-1 disabled on every CPU
#   awake-wfi   awake, screen blanked, LPI-1 disabled (the WFI-only floor; normal awake with
#               the screen blanked was 7.4 W in RUN-20261204-3fm6df)
# The battery's charge counter is read before and after each arm; the domains' idle states
# and /proc/interrupts are saved on both sides (the interrupts right around the suspend, to
# find what ends each ~0.51-s stay in the system state).
#
# On curiosity, in the GNOME session, from the repo root, in an ordinary terminal:
#   notes/runs/RUN-20261207-jbm6zx/run.sh
# It asks for sudo once and runs as root from then on. Battery at 95 % or less, charger
# unplugged, lid open, on a desk, hands off for ~40 min until it says it is done (the DC
# timer has been waking it 6-7 min late).
set -euo pipefail

if [ "$(id -u)" != 0 ]; then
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
for c in /sys/devices/system/cpu/cpu[0-9]*/cpuidle/state1; do
  [ "$(cat "$c/name")" = LPI-1 ] || { echo "$c is not LPI-1" >&2; exit 1; }
done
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
lpi1() {   # 0 allow, 1 disable LPI-1 on every CPU
  local c
  for c in /sys/devices/system/cpu/cpu[0-9]*/cpuidle/state1/disable; do echo "$1" > "$c"; done
}
cleanup() {
  lpi1 0 || true
  echo 0 > /sys/power/pm_debug_messages || true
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
  echo "timer $hold s, $rounds rounds"; } > "$out/env.txt"
: > "$out/readings.txt"
: > "$out/arms.txt"
since=$(date '+%Y-%m-%d %H:%M:%S')
echo 1 > /sys/power/pm_debug_messages

arm() {   # name, round
  local rc=0 f0 s0
  echo "== round $2/$rounds, $1 ($(date +%H:%M:%S)). Hands off."
  case $1 in *-wfi) lpi1 1 ;; *) lpi1 0 ;; esac
  psm 3; sleep 5
  domains "$1" "$2" before
  f0=$(cat /sys/power/suspend_stats/fail); s0=$(cat /sys/power/suspend_stats/success)
  reading "$1" "$2" before >> "$out/readings.txt"
  case $1 in
    awake-wfi) sleep "$hold" ;;
    s2idle*)
      echo "$hold" > "$tad/dc_alarm"
      cp /proc/interrupts "$out/interrupts-$2-$1-before.txt"
      echo freeze > /sys/power/state || rc=$?
      cp /proc/interrupts "$out/interrupts-$2-$1-after.txt" ;;
  esac
  reading "$1" "$2" after >> "$out/readings.txt"
  domains "$1" "$2" after
  lpi1 0
  echo "$1 $2 rc=$rc suspend_success+=$(( $(cat /sys/power/suspend_stats/success) - s0 )) fail+=$(( $(cat /sys/power/suspend_stats/fail) - f0 ))" >> "$out/arms.txt"
  # Let the battery's counter and the system settle before the next arm.
  sleep 20
}

for r in $(seq "$rounds"); do
  for a in s2idle s2idle-wfi awake-wfi; do arm "$a" "$r"; done
done
psm 0
journalctl --no-pager -o short-monotonic --since "$since" > "$out/journal.txt" 2>&1 || true

python3 -I - "$out" > "$out/result.txt" <<'EOF'
import glob, json, os, sys
d = sys.argv[1]
r = {}
for l in open(os.path.join(d, "readings.txt")):
    arm, rnd, when, t, charge, volt, cur, hot = l.split()
    r.setdefault(arm, {}).setdefault(rnd, {})[when] = dict(t=float(t), charge=int(charge), volt=int(volt), hot=int(hot))
status = {}
for l in open(os.path.join(d, "arms.txt")):
    arm, rnd, rest = l.split(" ", 2)
    status.setdefault(arm, {})[rnd] = rest.strip()

def irqs(f):
    lines = open(f).read().splitlines()
    ncpu = len(lines[0].split())
    res = {}
    for l in lines[1:]:
        p = l.split()
        counts = [int(x) for x in p[1:1 + ncpu] if x.isdigit()]
        res[p[0].rstrip(":")] = (sum(counts), " ".join(p[1 + len(counts):]))
    return res

def top_irqs(arm, rnd):
    b = os.path.join(d, f"interrupts-{rnd}-{arm}-before.txt")
    a = os.path.join(d, f"interrupts-{rnd}-{arm}-after.txt")
    if not (os.path.exists(a) and os.path.exists(b)):
        return None
    x, y = irqs(b), irqs(a)
    deltas = sorted(((y[k][0] - x[k][0], k, y[k][1]) for k in y if k in x), reverse=True)
    return [f"{n} {k} {name}" for n, k, name in deltas[:10] if n]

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
                    "status": status.get(arm, {}).get(rnd, ""), "irqs": top_irqs(arm, rnd)})
        secs += s; wh += e; mah += (b["charge"] - a["charge"]) / 1000
    arms[arm] = {"w": round(wh / (secs / 3600), 2), "secs": round(secs), "mah": round(mah, 1), "rounds": per}
print("===RESULT=== " + json.dumps(arms))
EOF
cat "$out/result.txt"
echo "Done. You can use the machine again."
