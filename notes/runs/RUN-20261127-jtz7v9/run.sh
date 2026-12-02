#!/usr/bin/env bash
# EXP-20261127-jtq8tp plan step 1 on curiosity, as an ordinary user: what sysfs, /proc and the
# NVIDIA driver offer to an unprivileged monitor, and the cost of reading each source.
#   notes/runs/<this run>/run.sh   (no dev shell needed)
set -uo pipefail
here=$(cd "$(dirname "$0")" && pwd)
out=${YAJNA_RUN_DIR:-$here/out}
mkdir -p "$out"
{
echo "== id"; id
echo "== thermal zones"
for z in /sys/class/thermal/thermal_zone*; do printf '%s %s %s\n' "$(basename "$z")" "$(cat "$z/type" 2>&1)" "$(cat "$z/temp" 2>&1)"; done
echo "== hwmon"
for h in /sys/class/hwmon/hwmon*; do
  echo "-- $(basename "$h") name=$(cat "$h/name" 2>&1)"
  for f in "$h"/*_input; do [ -e "$f" ] || continue; b=${f%_input}; printf '  %s label=%s value=%s\n' "$(basename "$f")" "$(cat "${b}_label" 2>/dev/null)" "$(cat "$f" 2>&1)"; done
done
echo "== cpufreq (cur, max) per cpu"
for c in /sys/devices/system/cpu/cpu[0-9]*; do printf '%s %s %s\n' "$(basename "$c")" "$(cat "$c/cpufreq/scaling_cur_freq" 2>&1)" "$(cat "$c/cpufreq/cpuinfo_max_freq" 2>&1)"; done
echo "== power_supply"
for s in /sys/class/power_supply/*; do echo "-- $(basename "$s") type=$(cat "$s/type" 2>&1)"; for k in online status power_now current_now voltage_now capacity energy_now; do [ -e "$s/$k" ] && printf '  %s=%s\n' "$k" "$(cat "$s/$k" 2>&1)"; done; done
echo "== RAPL / powercap"; ls /sys/class/powercap 2>&1
echo "== NVML"
ls -l /run/opengl-driver/lib/libnvidia-ml.so* 2>&1
nvidia-smi --query-gpu=name,utilization.gpu,memory.used,memory.total,temperature.gpu,power.draw,clocks.gr,clocks.sm,clocks.mem,clocks_event_reasons.active --format=csv 2>&1
echo "== cost per read (100 reads each, microseconds per read)"
time_read() { local s=$(date +%s%N); for i in $(seq 100); do cat "$@" >/dev/null 2>&1; done; echo "$(( ($(date +%s%N) - s) / 100 / 1000 )) us  $1"; }
time_read /sys/class/thermal/thermal_zone0/temp
time_read /sys/devices/system/cpu/cpu5/cpufreq/scaling_cur_freq
time_read /proc/stat
time_read /proc/meminfo
for h in /sys/class/hwmon/hwmon*; do f=$(ls "$h"/*_input 2>/dev/null | head -1); [ -n "$f" ] && time_read "$f"; done
s=$(date +%s%N); nvidia-smi --query-gpu=power.draw --format=csv,noheader >/dev/null 2>&1; echo "$(( ($(date +%s%N) - s) / 1000 )) us  nvidia-smi (one call, process start included)"
} > "$out/inventory.txt" 2>&1
cat "$out/inventory.txt"
