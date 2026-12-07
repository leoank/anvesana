#!/usr/bin/env bash
# RUN-20261207-mp9ez2 for EXP-20261203-qedsce: is it the firmware's system idle state that
# costs curiosity ~6 W in s2idle? RUN-20261207-jbm6zx: s2idle 13.2 W with the deep idle
# hierarchy, 7.2 W with the CPUs' core-off state (LPI-1) disabled, which keeps the cluster,
# package and system states all out. Awake, the cluster and package states save power and
# the system state is never used; its _LPI latency and residency are 0xFFFFFFFF us.
#
# NVIDIA's kernel gives each power domain a writable debugfs `state_disable` ("<idx> <0|1>",
# honoured by the s2idle path, which takes the deepest enabled state). Arms per round:
#   s2idle        as usual (system state allowed), woken by the ACPI time-and-alarm DC timer
#   s2idle-nosys  the system domain's only state disabled (ACPI0010:65536): clusters and
#                 package still power down
#   s2idle-nopkg  the system state and both package states disabled (ACPI0010:4096):
#                 clusters only
# The DC timer has only ever woken the machine out of the system state, so the two
# disabled arms are woken by hand: the script shows the time to press Enter (SECS after the
# start) before it blanks the screen. A late press is fine: each arm's length is measured.
# The battery's charge counter is read before and after each arm; the domains' idle states
# and /proc/interrupts are saved on both sides.
#
# On curiosity, in the GNOME session, from the repo root, in an ordinary terminal:
#   notes/runs/RUN-20261207-mp9ez2/run.sh
# It asks for sudo once and runs as root from then on. Battery at 95 % or less, charger
# unplugged, lid open, on a desk, ~45 min. Keep a clock at hand (phone): four times it asks
# for one Enter at a given time.
set -euo pipefail

if [ "$(id -u)" != 0 ]; then
  exec sudo env PATH="$PATH" RUN_USER="$(id -un)" RUN_UID="$(id -u)" RUN_GID="$(id -g)" \
    YAJNA_RUN_DIR="${YAJNA_RUN_DIR:-}" SECS="${SECS:-300}" ROUNDS="${ROUNDS:-2}" "$0" "$@"
fi
: "${RUN_USER:?run it as yourself, not as root: it re-runs itself under sudo}"

out="${YAJNA_RUN_DIR:-$(dirname "$0")/out}"
mkdir -p "$out"
out=$(cd "$out" && pwd)
secs=$SECS
rounds=$ROUNDS
bat=/sys/class/power_supply/BAT0
gp=/sys/kernel/debug/pm_genpd
sys=$gp/ACPI0010:65536/state_disable
pkg=$gp/ACPI0010:4096/state_disable
tad=$(readlink -f /sys/class/rtc/rtc1/device)        # ACPI000E, the time-and-alarm device
grep -q ACPI000E <<<"$tad" || { echo "rtc1 is not the ACPI time-and-alarm device" >&2; exit 1; }
[ "$(cat /sys/class/power_supply/PSR0/online)" = 0 ] || { echo "unplug the charger first" >&2; exit 1; }
[ -w "$sys" ] && [ -w "$pkg" ] || { echo "no writable state_disable for the system or package domain" >&2; exit 1; }
[ "$(wc -l < "$sys")" = 1 ] && [ "$(wc -l < "$pkg")" = 2 ] || { echo "unexpected domain states" >&2; exit 1; }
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
states() {   # 0 allow all; nosys; nopkg
  local s=0 p=0
  case $1 in nosys) s=1 ;; nopkg) s=1; p=1 ;; esac
  echo "0 $s" > "$sys"; echo "0 $p" > "$pkg"; echo "1 $p" > "$pkg"
}
cleanup() {
  states all || true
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
  for d in $gp/ACPI0010:*; do
    echo "== ${d##*/}"; cat "$d/idle_states"; echo "-- state_disable"; cat "$d/state_disable"
  done > "$out/domains-$2-$1-$3.txt"
}

{ uname -r; cat /proc/cmdline; cat /sys/power/mem_sleep
  grep -E 'EnableS0ix|PreserveVideo|DynamicPower' /proc/driver/nvidia/params || true
  echo "brightness $(cat /sys/class/backlight/*/brightness)/$(cat /sys/class/backlight/*/max_brightness)"
  echo "battery $cap %, charge counter fell $(( (c0 - c1) / 1000 )) mAh in 30 s before the run"
  for d in $gp/ACPI0010:*; do echo "== ${d##*/}"; cat "$d/idle_states_desc"; done
  echo "suspend $secs s, $rounds rounds"; } > "$out/env.txt"
: > "$out/readings.txt"
: > "$out/arms.txt"
since=$(date '+%Y-%m-%d %H:%M:%S')
echo 1 > /sys/power/pm_debug_messages

arm() {   # name, round
  local rc=0 f0 s0 at
  case $1 in
    s2idle) states all
      echo "== round $2/$rounds, $1 ($(date +%H:%M:%S)): the timer wakes it. Hands off." ;;
    *) states "${1#s2idle-}"
      at=$(date -d "+$(( secs + 15 )) seconds" +%H:%M)
      echo "== round $2/$rounds, $1 ($(date +%H:%M:%S)): press Enter once at $at, not before."
      sleep 10 ;;
  esac
  psm 3; sleep 5
  domains "$1" "$2" before
  f0=$(cat /sys/power/suspend_stats/fail); s0=$(cat /sys/power/suspend_stats/success)
  reading "$1" "$2" before >> "$out/readings.txt"
  echo "$secs" > "$tad/dc_alarm"
  cp /proc/interrupts "$out/interrupts-$2-$1-before.txt"
  echo freeze > /sys/power/state || rc=$?
  cp /proc/interrupts "$out/interrupts-$2-$1-after.txt"
  reading "$1" "$2" after >> "$out/readings.txt"
  domains "$1" "$2" after
  states all
  echo "$1 $2 rc=$rc suspend_success+=$(( $(cat /sys/power/suspend_stats/success) - s0 )) fail+=$(( $(cat /sys/power/suspend_stats/fail) - f0 )) wakeup_irq=$(cat /sys/power/pm_wakeup_irq 2>/dev/null || echo -)" >> "$out/arms.txt"
  # Let the battery's counter and the system settle before the next arm.
  sleep 20
}

for r in $(seq "$rounds"); do
  for a in s2idle s2idle-nosys s2idle-nopkg; do arm "$a" "$r"; done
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

def domains(arm, rnd):
    """Entries per domain state during the arm, from the idle_states usage column."""
    def parse(f):
        res, dom = {}, None
        for l in open(f):
            p = l.split()
            if l.startswith("=="):
                dom = p[1]
            elif p and p[0].startswith("S") and p[0][1:].isdigit():
                res[f"{dom}/{p[0]}"] = int(p[2])
        return res
    b = parse(os.path.join(d, f"domains-{rnd}-{arm}-before.txt"))
    a = parse(os.path.join(d, f"domains-{rnd}-{arm}-after.txt"))
    return {k: a[k] - b[k] for k in a if k in b and a[k] != b[k]}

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
    x = irqs(os.path.join(d, f"interrupts-{rnd}-{arm}-before.txt"))
    y = irqs(os.path.join(d, f"interrupts-{rnd}-{arm}-after.txt"))
    deltas = sorted(((y[k][0] - x[k][0], k, y[k][1]) for k in y if k in x), reverse=True)
    return [f"{n} {k} {name}" for n, k, name in deltas[:8] if n]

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
                    "status": status.get(arm, {}).get(rnd, ""), "domains": domains(arm, rnd),
                    "irqs": top_irqs(arm, rnd)})
        secs += s; wh += e; mah += (b["charge"] - a["charge"]) / 1000
    arms[arm] = {"w": round(wh / (secs / 3600), 2), "secs": round(secs), "mah": round(mah, 1), "rounds": per}
print("===RESULT=== " + json.dumps(arms))
EOF
cat "$out/result.txt"
echo "Done. You can use the machine again."
