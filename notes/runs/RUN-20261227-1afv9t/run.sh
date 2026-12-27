#!/usr/bin/env bash
# RUN-20261227-1afv9t for EXP-20261226-sm9r30: does curiosity reach the firmware's deepest state in s2idle once the
# SSD's PCIe link may go to L1.2? The link module and the trial system are built by build.nix; this
# needs the trial system booted (nvme.quirks=144d:a80a:simple_suspend). Two arms, system state allowed:
#   as-is   the SSD shut down for the sleep, its link as the firmware leaves it (no link states)
#   link    the same, with n1x-nvme-link loaded: ASPM L1 and PCI-PM L1.1/L1.2 on the SSD's link
# Taken from RUN-20261226-sma2zc/run.sh. The PCI core's debug messages are on, so the journal says which
# state each PCI device was in. The module is unloaded at the end.
#
# On curiosity, in the GNOME session, from the repo root, in an ordinary terminal:
#   notes/runs/RUN-20261227-1afv9t/run.sh
# Battery at 95 % or less, charger unplugged, lid open, on a desk, ~9 min, one Enter per arm.
set -euo pipefail

if [ "$(id -u)" != 0 ]; then
  [ "$(awk '/MemTotal/ {print $2}' /proc/meminfo)" -gt 100000000 ] || { echo "Linux has under 100 GB: the GPU reservation is not at 4 GB" >&2; exit 1; }
  exec sudo env PATH="$PATH" RUN_USER="$(id -un)" RUN_UID="$(id -u)" RUN_GID="$(id -g)" \
    YAJNA_RUN_DIR="${YAJNA_RUN_DIR:-}" SECS="${SECS:-300}" ROUNDS="${ROUNDS:-1}" LINK_KO="${LINK_KO:-$HOME/.local/state/n1x-nvme-link/n1x-nvme-link.ko}" "$0" "$@"
fi
: "${RUN_USER:?run it as yourself, not as root: it re-runs itself under sudo}"

out="${YAJNA_RUN_DIR:-$(dirname "$0")/out}"
mkdir -p "$out"
out=$(cd "$out" && pwd)
secs=$SECS
ssd=/sys/bus/pci/devices/0000:01:00.0
grep -q 'nvme.quirks=144d:a80a:simple_suspend' /proc/cmdline || { echo "this is not the trial system: start it with try-system first" >&2; exit 1; }
[ "$(cat $ssd/vendor):$(cat $ssd/device)" = 0x144d:0xa80a ] || { echo "the SSD is not the one the trial is for" >&2; exit 1; }
[ -f "$LINK_KO" ] || { echo "no module at $LINK_KO" >&2; exit 1; }
pcidbg() { echo "file drivers/pci/pci-driver.c $1p" > /sys/kernel/debug/dynamic_debug/control; }
links() { for l in l1_aspm l1_1_pcipm l1_2_pcipm; do printf '%s=%s ' "$l" "$(cat $ssd/link/$l)"; done; echo; }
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
  pcidbg - || true
  if [ -d /sys/module/n1x_nvme_link ]; then rmmod n1x-nvme-link || true; fi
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

{ uname -r; cat /proc/cmdline; grep MemTotal /proc/meminfo; cat /sys/power/mem_sleep
  grep -E 'EnableS0ix|PreserveVideo|DynamicPower' /proc/driver/nvidia/params || true
  echo "brightness $(cat /sys/class/backlight/*/brightness)/$(cat /sys/class/backlight/*/max_brightness)"
  echo "battery $cap %, charge counter fell $(( (c0 - c1) / 1000 )) mAh in 30 s before the run"
  for d in $gp/ACPI0010:*; do echo "== ${d##*/}"; cat "$d/idle_states_desc"; done
  echo "suspend $secs s, $rounds rounds"; } > "$out/env.txt"
: > "$out/readings.txt"
: > "$out/arms.txt"
since=$(date '+%Y-%m-%d %H:%M:%S')
echo 1 > /sys/power/pm_debug_messages
pcidbg +
: > "$out/links.txt"

arm() {   # name, round
  local rc=0 f0 s0 at
  case $1 in
    as-is) secs=120 ;;
    link) secs=$SECS; insmod "$LINK_KO" ;;
  esac
  states all
  echo "$1: $(links)" | tee -a "$out/links.txt"
  at=$(date -d "+$(( secs + 15 )) seconds" +%H:%M:%S)
  echo "== $1 (now $(date +%H:%M:%S)): press Enter once just after $at. If it is awake by then, do nothing."
  sleep 10
  sync; psm 3; sleep 5
  domains "$1" "$2" before
  f0=$(cat /sys/power/suspend_stats/fail); s0=$(cat /sys/power/suspend_stats/success)
  reading "$1" "$2" before >> "$out/readings.txt"
  echo "$secs" > "$tad/dc_alarm"
  cp /proc/interrupts "$out/interrupts-$2-$1-before.txt"
  echo freeze > /sys/power/state || rc=$?
  cp /proc/interrupts "$out/interrupts-$2-$1-after.txt"
  reading "$1" "$2" after >> "$out/readings.txt"
  domains "$1" "$2" after
  echo "$1 after: $(links)" >> "$out/links.txt"
  echo "$1 $2 rc=$rc suspend_success+=$(( $(cat /sys/power/suspend_stats/success) - s0 )) fail+=$(( $(cat /sys/power/suspend_stats/fail) - f0 )) wakeup_irq=$(cat /sys/power/pm_wakeup_irq 2>/dev/null || echo -)" >> "$out/arms.txt"
  # Let the battery's counter and the system settle before the next arm.
  sleep 20
}

for r in $(seq "$rounds"); do
  for a in as-is link; do arm "$a" "$r"; done
done
psm 0
cat $ssd/nvme/nvme0/state > "$out/ssd.txt"; btrfs device stats / >> "$out/ssd.txt" 2>&1 || true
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
cat "$out/links.txt" "$out/ssd.txt"
echo "Done. You can use the machine again."
