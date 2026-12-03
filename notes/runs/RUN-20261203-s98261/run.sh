#!/usr/bin/env bash
# RUN-20261203-s98261 for EXP-20261203-qedsce, step 4 (the probe): does s2idle on curiosity
# reach the cluster and system idle states that NVIDIA's kernel builds from the firmware's
# hierarchical _LPI as power domains, and what does the machine draw awake with the screen off?
#
# On curiosity, in the GNOME session, from the repo root, in an ordinary terminal (sudo asks
# for the password or the finger once):
#   notes/runs/RUN-20261203-s98261/run.sh
# Charger unplugged, lid open, on a desk; do not touch the keyboard, touchpad or screen until
# it says it is done (~8 min): any input turns the blanked screen back on.
#
# Phases, each between two snapshots of the power domains' debugfs counters
# (/sys/kernel/debug/pm_genpd, root only) and the per-CPU idle counters:
#   on     2 min awake, idle, screen on (battery current every 5 s)
#   off    2 min awake, idle, screen blanked through mutter's PowerSaveMode
#   sleep  one s2idle of SECS (120) seconds, woken by the ACPI time-and-alarm DC timer,
#          with the kernel's PM debug messages on (each wakeup's IRQ in the log)
set -euo pipefail

out="${YAJNA_RUN_DIR:-$(dirname "$0")/out}"
mkdir -p "$out"
out=$(cd "$out" && pwd)     # absolute: the root snapshot shell works from debugfs
secs=${SECS:-120}
phase_s=120
bat=/sys/class/power_supply/BAT0
tad=$(readlink -f /sys/class/rtc/rtc1/device)        # ACPI000E, the time-and-alarm device
grep -q ACPI000E <<<"$tad" || { echo "rtc1 is not the ACPI time-and-alarm device" >&2; exit 1; }
[ "$(cat /sys/class/power_supply/PSR0/online)" = 0 ] || { echo "unplug the charger first" >&2; exit 1; }

sudo -v
# Keep sudo's timestamp fresh: the snapshot after the resume comes ~6 min after this prompt.
( while sleep 60; do sudo -n -v 2>/dev/null || exit; done ) &
keepalive=$!
psm() {   # mutter's power-save mode: 0 on, 3 off
  gdbus call --session --dest org.gnome.Mutter.DisplayConfig --object-path /org/gnome/Mutter/DisplayConfig \
    --method org.freedesktop.DBus.Properties.Set org.gnome.Mutter.DisplayConfig PowerSaveMode "<int32 $1>" >/dev/null
}
dbg0=$(cat /sys/power/pm_debug_messages)
cleanup() {
  kill "$keepalive" 2>/dev/null || true
  psm 0 || true
  sudo -n sh -c "echo $dbg0 > /sys/power/pm_debug_messages" 2>/dev/null || true
}
trap cleanup EXIT

gsnap() {   # label: the power domains' debugfs files, ':' in names made '_'
  sudo -n sh -c '
    d=$1; mkdir -p "$d"
    cd /sys/kernel/debug/pm_genpd || exit 1
    for f in pm_genpd_summary */*; do
      [ -f "$f" ] || continue
      t=$d/$(printf %s "$f" | tr : _); mkdir -p "${t%/*}"
      cat "$f" > "$t" 2>/dev/null || true
    done
    chown -R "$2" "$d"' sh "$out/genpd/$1" "$(id -u):$(id -g)"
  for c in /sys/devices/system/cpu/cpu[0-9]*; do
    for s in "$c"/cpuidle/state*; do
      printf '%s %s %s %s\n' "${c##*/}" "$(cat "$s/name")" "$(cat "$s/usage")" "$(cat "$s/s2idle/usage" 2>/dev/null || echo -)"
    done
  done > "$out/genpd/$1/cpuidle.txt"
  date +%s > "$out/genpd/$1/t"
}
battery() {   # label, seconds: battery current and voltage every 5 s
  local i
  for i in $(seq $(( $2 / 5 ))); do
    printf '%s %s %s %s\n' "$1" "$(date +%s)" "$(cat $bat/current_now)" "$(cat $bat/voltage_now)"
    sleep 5
  done >> "$out/battery.txt"
}

# What this ran under.
{ uname -r; cat /proc/cmdline; cat /sys/power/mem_sleep
  grep -E 'EnableS0ix|PreserveVideo|DynamicPower' /proc/driver/nvidia/params || true
  echo "brightness $(cat /sys/class/backlight/*/brightness)/$(cat /sys/class/backlight/*/max_brightness)"
  journalctl -b -k --no-pager -o cat | grep -E 'hierarchical LPI|PSCI|psci' || true; } > "$out/env.txt"
sudo -n cat /sys/kernel/debug/psci > "$out/psci.txt" 2>&1 || true
: > "$out/battery.txt"

echo "Phase on: ${phase_s} s awake, screen on. Hands off."
gsnap 0-start
battery on "$phase_s"
gsnap 1-on

echo "Phase off: ${phase_s} s awake, screen blanked. Hands off."
psm 3
battery off "$phase_s"
psm 0
gsnap 2-off

echo "Phase sleep: s2idle for $secs s, woken by the DC timer. Hands off until it is back."
sudo -n sh -c "echo 1 > /sys/power/pm_debug_messages"
sudo -n cat /sys/kernel/debug/wakeup_sources > "$out/wakeup_sources-before.txt" 2>&1 || true
since=$(date '+%Y-%m-%d %H:%M:%S')
s0=$(cat /sys/power/suspend_stats/success)
f0=$(cat /sys/power/suspend_stats/fail)
sudo -n sh -c "echo $secs > $tad/dc_alarm"
t_arm=$(date +%s)
systemctl suspend
while [ "$(cat /sys/power/suspend_stats/success)" = "$s0" ] && [ $(( $(date +%s) - t_arm )) -lt $((secs + 600)) ]; do
  sleep 1
done
t_wake=$(date +%s)
gsnap 3-sleep
sudo -n cat /sys/kernel/debug/wakeup_sources > "$out/wakeup_sources-after.txt" 2>&1 || true
sudo -n sh -c "echo $dbg0 > /sys/power/pm_debug_messages"
echo "suspend failures during the run: $(( $(cat /sys/power/suspend_stats/fail) - f0 ))" > "$out/suspend-failures.txt"
sleep 5
journalctl -k --no-pager -o short-monotonic --since "$since" > "$out/kernel.txt" 2>&1 || true

python3 -I - "$out" "$t_arm" "$t_wake" "$secs" > "$out/result.txt" <<'EOF'
import json, os, re, statistics, sys
d, t_arm, t_wake, secs = sys.argv[1], int(sys.argv[2]), int(sys.argv[3]), int(sys.argv[4])
g = os.path.join(d, "genpd")
snaps = sorted(os.listdir(g))

def states(snap):
    """{domain: {state: {column: number}}} from each domain's idle_states."""
    res = {}
    root = os.path.join(g, snap)
    for dom in sorted(os.listdir(root)):
        p = os.path.join(root, dom, "idle_states")
        if not os.path.isfile(p):
            continue
        lines = open(p).read().splitlines()
        if not lines:
            continue
        cols = lines[0].replace("Time Spent(ms)", "time_ms").split()[1:]
        res[dom] = {}
        for l in lines[1:]:
            f = l.split()
            if len(f) < 2:
                continue
            res[dom][f[0]] = {c.lower(): int(v) for c, v in zip(cols, f[1:]) if re.fullmatch(r"-?\d+", v)}
    return res

def cpuidle(snap):
    r = {}
    for l in open(os.path.join(g, snap, "cpuidle.txt")):
        cpu, name, usage, s2 = l.split()
        r[(cpu, name)] = (int(usage), int(s2) if s2 != "-" else 0)
    return r

def delta(a, b):
    sa, sb = states(a), states(b)
    out = {}
    for dom, st in sb.items():
        for s, cols in st.items():
            base = sa.get(dom, {}).get(s, {})
            dd = {c: v - base.get(c, 0) for c, v in cols.items() if c in ("usage", "rejected", "above", "below", "time_ms", "s2idle")}
            if any(dd.values()):
                out.setdefault(dom, {})[s] = dd
    ca, cb = cpuidle(a), cpuidle(b)
    cpus = {}
    for k, (u, s2) in cb.items():
        u0, s20 = ca.get(k, (0, 0))
        if u - u0 or s2 - s20:
            cpus.setdefault(k[1], {"usage": 0, "s2idle": 0})
            cpus[k[1]]["usage"] += u - u0
            cpus[k[1]]["s2idle"] += s2 - s20
    return {"domains": out, "cpuidle_all_cpus": cpus}

bat = [l.split() for l in open(os.path.join(d, "battery.txt"))]
w = lambda ph: round(statistics.mean(int(c) * int(v) / 1e12 for p, _, c, v in bat if p == ph), 2)
print("===RESULT=== " + json.dumps({
    "awake_screen_on_w": w("on"), "awake_screen_off_w": w("off"),
    "asleep_s": t_wake - t_arm, "alarm_s": secs, "woke_on_alarm": abs(t_wake - t_arm - secs) <= 60,
    "domains_listed": sorted(states(snaps[-1])),
    "on": delta(snaps[0], snaps[1]), "off": delta(snaps[1], snaps[2]), "sleep": delta(snaps[2], snaps[3]),
}))
EOF
cat "$out/result.txt"
echo "Done. You can use the machine again."
